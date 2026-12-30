"""Bundle standalone exterior exports for release transport, keeping each GLB independent."""

import json
from hashlib import file_digest, sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ROOT = Path(__file__).resolve().parents[1]
DIST = ROOT / "dist"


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
            for name in [
                "scene.json",
                "parcel-index.json",
                "wiki.md",
                *(m + ".glb" for m in sorted(members)),
            ]:
                data = (folder / name).read_bytes()
                filename = prefix + name
                if filename in names:
                    raise ValueError(filename)
                names.add(filename)
                bundle.writestr(ZipInfo(filename), data, ZIP_DEFLATED, compresslevel=1)
                assets[Path(name).stem] = dict(
                    url=filename,
                    format=Path(name).suffix[1:],
                    group="game",
                    bytes=len(data),
                    sha256=sha256(data).hexdigest(),
                    dependencies=[],
                )
            assets["scene"]["dependencies"] = [
                dict(parcel=key, asset=m["asset"]) for m in group["members"]
            ]
            extras[key] = dict(
                **meta,
                bounds=index["bounds"],
                file_prefix=prefix,
                assets=assets,
                attribution=prefix + "wiki.md",
            )
        bundle.writestr(ZipInfo("parcels.json"), json.dumps(extras), ZIP_DEFLATED)
    sums = DIST / "SHA256SUMS"
    lines = [
        line
        for line in sums.read_text().splitlines()
        if not line.endswith("  " + output.name)
    ]
    with output.open("rb") as stream:
        lines.append(file_digest(stream, "sha256").hexdigest() + "  " + output.name)
    sums.write_text("\n".join(lines) + "\n")
    print(f"Packaged {len(extras)} standalone parcels")


if __name__ == "__main__":
    build()
