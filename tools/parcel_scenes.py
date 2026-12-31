"""Bundle standalone exterior exports for release transport, keeping each GLB independent."""

import json
import gameplay
import shutil
import observations
from hashlib import file_digest, sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ROOT = Path(__file__).resolve().parents[1]
DIST = ROOT / "dist"


def regional_tiles():
    """Publish individual COGs for range readers, with a relocatable index."""
    root = ROOT / "tools/exteriors/rust/data/ground"
    tiles = []
    for name, info in json.loads((root / "tiles.json").read_text()).items():
        path = root / name
        dest = DIST / ("ground-" + name.replace("/", "-"))
        shutil.copyfile(path, dest)
        tiles.append(
            dict(
                file=dest.name,
                grid=info["grid"],
                layer=path.parent.name,
                bytes=dest.stat().st_size,
                sha256=sha256(dest.read_bytes()).hexdigest(),
            )
        )
        yield dest
    index = DIST / "regional-terrain.json"
    index.write_text(
        json.dumps(
            dict(
                crs="EPSG:4326",
                height="Game Y in metres, no physical vertical datum",
                encoding="Int16 centimetres. Apply TIFF scale 0.01 and offset -0.05 after masking NoData.",
                grid="Spacing in metres, first game column and first game row",
                source="Mandatory Fun Time game terrain, Macon-Bibb County Government IT GIS",
                tiles=tiles,
            ),
            indent=2,
        )
        + "\n"
    )
    yield index


def build():
    core = json.loads((DIST / "catalog.json").read_text())["parcels"]
    extras = {}
    names = set()
    output = DIST / "parcel-scenes.zip"
    with ZipFile(output, "w") as bundle:
        for manifest in sorted((ROOT / "parcels").rglob("manifest.json")):
            meta = json.loads(manifest.read_text())
            key = meta["id"]
            if key in core:
                continue
            folder = ROOT / "target/game" / manifest.parent.name
            index = json.loads((folder / "parcel-index.json").read_text())
            group = json.loads((folder / "scene.json").read_text())
            if (
                index["parcel"] != meta
                or group["parcel"] != key
                or group["kind"] != "parcel"
                or not group["members"]
                or key in extras
            ):
                raise ValueError(f"Inconsistent scene for {key}")
            prefix = folder.name + "-"
            assets = {}
            members = {member["asset"] for member in group["members"]}
            if any(m["parcel"] != key for m in group["members"]) or members != {
                n["id"] for n in index["nodes"] if n["id"] != "scene"
            }:
                raise ValueError(f"Inconsistent dependencies for {key}")
            coverage = index["terrain_coverage"]
            if coverage not in ("parcel", "model-extent", "site-boundary") or "terrain" not in members:
                raise ValueError(f"Missing terrain for {key}")
            gis = ROOT / "target/gis" / folder.name
            layers = ["game-height.tif", "contours.geojson", coverage + ".geojson"]
            if observations.check_layer(manifest.parent, gis, members):
                layers.append(observations.LAYER)
            for name in [
                *layers,
                "scene.json",
                "gameplay.json",
                "parcel-index.json",
                "wiki.md",
                "names.json",
                *(m + ".glb" for m in sorted(members)),
            ]:
                data = ((gis if name in layers else folder) / name).read_bytes()
                filename = prefix + name
                if filename in names:
                    raise ValueError(filename)
                names.add(filename)
                bundle.writestr(ZipInfo(filename), data, ZIP_DEFLATED, compresslevel=1)
                assets[Path(name).stem] = dict(
                    url=filename,
                    format=Path(name).suffix[1:],
                    group="gis" if name in layers else "game",
                    bytes=len(data),
                    sha256=sha256(data).hexdigest(),
                    dependencies=[],
                )
            gameplay.catalog(assets, key)
            assets["scene"]["dependencies"] = [
                dict(parcel=key, asset=m["asset"]) for m in group["members"]
            ]
            extras[key] = dict(
                **meta,
                bounds=index["bounds"],
                terrain_coverage=coverage,
                file_prefix=prefix,
                assets=assets,
                attribution=prefix + "wiki.md",
            )
        bundle.writestr(ZipInfo("parcels.json"), json.dumps(extras), ZIP_DEFLATED)
    sums = DIST / "SHA256SUMS"
    survey = DIST / "observations.zip"
    observations.export_all(ROOT, survey)
    outputs = [output, survey, *regional_tiles()]
    replace = {p.name for p in outputs}
    lines = [
        line
        for line in sums.read_text().splitlines()
        if line.split("  ")[1] not in replace
    ]
    for path in outputs:
        with path.open("rb") as stream:
            lines.append(file_digest(stream, "sha256").hexdigest() + "  " + path.name)
    sums.write_text("\n".join(lines) + "\n")
    print(f"Packaged {len(extras)} standalone parcels")


if __name__ == "__main__":
    build()
