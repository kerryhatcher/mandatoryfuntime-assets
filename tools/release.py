"""Build and check a tagged Washington Park release without network or database access."""

import hashlib
import json
import gameplay
import os
import re
import shutil
import sys
import tempfile
import tomllib
import zipfile
from collections import defaultdict
from pathlib import Path

import fiona
import numpy as np
import objects
import materials
import park
import shared
from export import build_all
from sites import SITES
import rasterio
import shapely as sh
import trimesh
from shapely.geometry import shape

ROOT = Path(__file__).resolve().parents[1]
PACK = ROOT / "parcels/us/ga/bibb/Q073-0648"
TOOLS = ROOT / "tools"


def info(path):
    return {
        "bytes": path.stat().st_size,
        "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
    }


def game_files(files, scratch):
    """Use the lightweight variant under each original local ID in offline packs."""
    packed = files.copy()
    scene = json.loads(files["scene.json"].read_text())
    for name in files:
        if name.endswith("-shared.glb"):
            packed[name.removesuffix("-shared.glb") + ".glb"] = packed.pop(name)
    for member in scene["members"]:
        member["asset"] = member["asset"].removesuffix("-shared")
        assert member["asset"] + ".glb" in packed
    local = scratch / "scene.json"
    local.write_text(json.dumps(scene, indent=2) + "\n")
    packed["scene.json"] = local
    return packed


def archive(output, files, meta):
    records = {name: info(path) for name, path in files.items()}
    with zipfile.ZipFile(output, "w") as z:
        for name, path in sorted(files.items()):
            z.writestr(
                zipfile.ZipInfo(name),
                path.read_bytes(),
                compress_type=zipfile.ZIP_DEFLATED,
            )
        z.writestr(
            zipfile.ZipInfo("manifest.json"),
            json.dumps({**meta, "files": records}, indent=2),
        )
    with zipfile.ZipFile(output) as z:
        assert z.testzip() is None


def validate_entrances(shell, kind, origin, placement):
    # Project only the shell geometry in the door jambs onto each facade.
    # Coordinates use the local survey frames of the two building recipes.
    if kind == "library":
        u, v, floor = 0.964095, 0.265556, 34.35
        doors = [(0, -924.3, 233.7, 4.83, 2.14), (1, 251.0, -958.75, 1.92, 2.16)]
    else:
        u, v, floor = 0.96363, 0.267238, 33.0
        doors = [(1, 166.1, -1054.3, 1.9, 2.4), (1, 166.6, -1016.1, 1.9, 2.4)]
    xyz = shell.copy().apply_transform(placement).triangles
    xz = (xyz[:, :, [0, 2]] + origin) @ np.linalg.inv([[u, -v], [v, u]])
    for axis, plane, mid, width, height in doors:
        near = np.all(abs(xz[:, :, axis] - plane) < 0.17, axis=1)
        face = np.stack([xz[:, :, 1 - axis] - mid, xyz[:, :, 1] - floor], axis=2)[near]
        polys = sh.polygons(face)
        cover = sh.union_all(polys[sh.area(polys) > 1e-7])
        opening = sh.box(-width / 2, 0, width / 2, height)
        assert cover.buffer(0.0002).covers(opening), f"Gap in {kind} entrance at {mid}"


def validate(pack, game, gis, meta):
    kind = meta.get("model", "park")
    for file in game.glob("*.glb"):
        scene = trimesh.load_scene(
            file, process=False, merge_primitives=True, skip_materials=True
        )
        assert scene.geometry and np.isfinite(scene.bounds).all()
    group = json.loads((game / "scene.json").read_text())
    assert group["schema"] == "mft-group/1" and group["kind"] == "parcel"
    assert group["parcel"] == meta["id"]
    positions = json.loads((game / "placement.json").read_text())
    assert group["game_xz_origin"] == positions["game_xz_origin"]
    members = {m["node"]: m for m in group["members"]}
    assert len(members) == len(group["members"])
    nodes = set(members)
    for name, member in members.items():
        assert member["parcel"] == meta["id"]
        asset = "terrain-surface" if name == "terrain" else name
        if (game / f"{asset}-shared.glb").is_file():
            asset += "-shared"
        assert member["asset"] == asset
        assert np.allclose(
            member["matrix"], np.eye(4) if name == "terrain" else positions[name]
        )
        nodes.update(member["children"])
    assert not (game / "scene.glb").exists()
    assert not any(name.endswith("-interior") for name in nodes)
    index = json.loads((game / "parcel-index.json").read_text())
    optional = {n["id"] for n in index["nodes"] if n.get("optional")}
    if kind in ("library", "usps"):
        interior = kind + "-interior"
        assert optional == {interior}
        assert positions[kind] == positions[interior]
        assert index["interiors"][kind][0]["translation_m"] == [0, 0, 0]
        assert index["interiors"]["scene"][0]["asset"] == interior
        shell = trimesh.load_scene(game / f"{kind}.glb", process=False)
        outer = shell.to_geometry()
        validate_entrances(outer, kind, meta["origin_game_xz"], positions[kind])
    if kind == "library":
        assert {"library", "library-paths"} <= nodes
    elif kind == "usps":
        fleet = {
            f"{prefix}-{i:02}": model
            for prefix, model, count in [
                ("car", "transport/cars/passenger", 23),
                ("mail-van", "transport/postal/van", 8),
                ("garage-truck", "transport/postal/garage", 1),
                ("dock-truck", "transport/postal/dock", 3),
            ]
            for i in range(1, count + 1)
        }
        assert fleet == {
            n["id"]: n["model"]
            for n in index["nodes"]
            if n.get("model", "").startswith("transport/")
        }
        assert fleet.keys() <= members.keys()
        assert len({tuple(row[3] for row in positions[k][:3]) for k in fleet}) == len(fleet)
        assert {
            "usps",
            "postal-garage",
            "postal-yard",
            "usps-paths",
        } <= nodes
    water = {node for node in nodes if node.endswith(".water")}
    if kind == "park":
        materials.validate(game)
        assert {
            "bridge-01",
            "terrain",
            "bench-01",
            "tree-01",
            "fountain",
            "stream",
            "stone-house",
            "brick-paths",
        } <= nodes
        assert "stream.water" in water
        for child in water:
            parent = child.removesuffix(".water")
            assert child in members[parent]["children"]
            standalone = trimesh.load_scene(
                game / f"{parent}.glb",
                process=False,
                merge_primitives=True,
                skip_materials=True,
            )
            assert standalone.graph.transforms.parents[child] == parent
    nodes -= water
    nodes |= optional
    assert nodes == {
        p.stem for p in game.glob("*.glb") if not p.stem.endswith("-shared")
    } - {"terrain-surface"}
    for name, count in [
        *([("site-boundary", 1)] if "site_boundary" in meta else []),
        ("parcel", len(meta.get("parcel_ids", [pack.name]))),
        ("footprints", 0 if kind == "park" else None),
        ("modeled-buildings", {"park": 1, "library": 8, "usps": 13}[kind]),
        ("objects", len(nodes) - 1),
        ("crossings", int(kind == "park")),
        ("contours", None),
    ]:
        features = json.loads((gis / f"{name}.geojson").read_text())["features"]
        assert all(shape(f["geometry"]).is_valid for f in features)
        with fiona.open(
            gis / ("park.gpkg" if kind == "park" else "site.gpkg"), layer=name
        ) as layer:
            assert layer.crs.to_epsg() == 2240 and len(layer) == len(features)
            assert len(layer) == count if count is not None else len(layer) > 0
    x, z, grid, transform = park.grid(pack, meta)
    with rasterio.open(gis / "game-height.tif") as src:
        assert src.crs.to_epsg() == 2240 and src.nodata == -9999
        data = src.read(1, masked=True)
        assert data.count() > 5000 and data.mask.any()
        assert np.array_equal(data.compressed(), grid[~data.mask].astype("float32"))
        assert np.allclose(src.xy(0, 0), transform * (x, z), rtol=0, atol=0.001)
        model = trimesh.load_scene(
            game / "terrain.glb",
            process=False,
            merge_primitives=True,
            skip_materials=True,
        ).to_geometry()
        vx, y, vz = model.vertices.T
        ox, oz = meta["origin_game_xz"]
        expected = park.interpolate(grid, vx + ox - x, vz + oz - z)
        assert np.max(abs(y - expected)) < 0.0001
    raw, _ = objects.collect(pack, kind)
    grades = raw.get("grades", [])
    batch_tris = defaultdict(int)
    for bname, _, _, _, count in raw["batches"]:
        batch_tris[bname] += count // 3
    surface_nodes = sorted({name for name, *_ in raw["surfaces"]})
    by_layer = defaultdict(sh.Polygon)
    for name in surface_nodes:
        surf = trimesh.load_scene(
            game / f"{name}.glb",
            process=False,
            merge_primitives=True,
            skip_materials=True,
        ).to_geometry()
        surf.apply_transform(members[name]["matrix"])
        tris = surf.vertices[surf.faces[batch_tris[name] :]]
        gx = tris[:, :, 0] + ox
        gz = tris[:, :, 2] + oz
        ground_y = park.interpolate(grid, gx - x, gz - z)
        if grades:
            ground_y = park.apply_grades(
                gx.ravel(), gz.ravel(), ground_y.ravel(), grades
            ).reshape(ground_y.shape)
        dy = tris[:, :, 1] - ground_y
        tri_layers = np.rint(dy.mean(axis=1) / 0.009).astype(int)
        assert np.all(tri_layers >= 1)
        assert np.allclose(dy, tri_layers[:, None] * 0.009, rtol=0, atol=1e-4)
        for layer in np.unique(tri_layers):
            polys = sh.polygons(tris[tri_layers == layer][:, :, [0, 2]])
            footprint = sh.union_all(polys)
            assert float(sh.area(polys).sum() - footprint.area) <= 1e-5
            overlap = footprint.intersection(by_layer[int(layer)]).area
            assert overlap <= 1e-6, (
                f"coplanar surface overlap on layer {layer} for {name}: {overlap:.8f} m^2"
            )
            by_layer[int(layer)] = by_layer[int(layer)].union(footprint)


def release(tag, output):
    meta = json.loads((PACK / "manifest.json").read_text())
    version = meta["version"]
    prefix = meta["id"].replace("/", "-")
    if not re.fullmatch(r"\d+\.\d+\.\d+", version) or tag not in (
        f"v{version}",
        f"{prefix}-v{version}",
        *(f"us-ga-bibb-{key}-v{version}" for key in SITES),
    ):
        raise ValueError("tag must match the parcel manifest version")
    repo = os.environ.get("GITHUB_REPOSITORY", "kerryhatcher/mandatoryfuntime-assets")
    base = f"https://github.com/{repo}/releases/download/{tag}/"
    for name in ("mft-assets", "mft-movement"):
        crate = ROOT / "crates" / name
        crate_version = tomllib.loads((crate / "Cargo.toml").read_text())["package"][
            "version"
        ]
        if tag.startswith("v") and version != crate_version:
            raise ValueError(f"workspace tag must match {name} version")
        package = ROOT / f"target/package/{name}-{crate_version}.crate"
        if not package.is_file():
            raise ValueError(f"run cargo package -p {name} first")
        shutil.copy(package, output)
    with tempfile.TemporaryDirectory() as tmp:
        results = build_all(Path(tmp))
        sources = [
            TOOLS / name
            for name in (
                "park.py",
                "gameplay.py",
                "gameplay.rs",
                "sites.py",
                "objects.py",
                "terrain.py",
                "site_boundary.py",
                "materials.py",
                "observations.py",
                "shared.py",
                "snapshot.py",
                "pyproject.toml",
                "uv.lock",
                "export.py",
            )
        ]
        sources.extend(materials.files())
        sources.extend(
            p for p in (ROOT / "shared").rglob("*")
            if p.is_file() and p.suffix in {".rs", ".json", ".md"}
        )
        sources.extend((TOOLS / "geometry/src").glob("*.rs"))
        sources.extend([TOOLS / "geometry/Cargo.toml", TOOLS / "geometry/Cargo.lock"])
        for pack, *_ in results:
            sources.extend(
                p
                for p in pack.rglob("*")
                if p.is_file()
                and p.suffix in {".rs", ".json", ".tif", ".geojson", ".md"}
            )
        common = {"LICENSE": ROOT / "LICENSE", "README.md": ROOT / "README.md"}
        archive(
            output / "source.zip",
            {
                **common,
                "ATTRIBUTION.md": PACK / "ATTRIBUTION.md",
                **{str(p.relative_to(ROOT)): p for p in sources},
            },
            meta,
        )
        catalog = {"schema": 1, "parcels": {}}
        group = json.loads((Path(tmp) / "game/intersection.json").read_text())
        assert group["kind"] == "intersection" and group["schema"] == "mft-group/1"
        assert group["game_xz_origin"] == meta["origin_game_xz"]
        assert len(group["members"]) == len(results)
        groups = {m["parcel"]: m for m in group["members"]}
        for pack, site, game, gis, bounds in results:
            interiors = json.loads((game / "parcel-index.json").read_text())[
                "interiors"
            ]
            assert (
                site["version"] == version
                and site["game_commit"] == meta["game_commit"]
            )
            validate(pack, game, gis, site)
            if (game / "parcel-index.json").read_bytes() != (
                pack / "parcel-index.json"
            ).read_bytes():
                raise ValueError(
                    f"Refresh {pack}/parcel-index.json from {game} after export"
                )
            member = groups[site["id"]]
            assert member["asset"] == "scene"
            offset = np.eye(4)
            offset[[0, 2], 3] = np.subtract(
                site["origin_game_xz"], meta["origin_game_xz"]
            )
            assert np.allclose(member["matrix"], offset)
            prefix = "" if pack == PACK else pack.name + "-"
            assets = {}
            credit = pack / "ATTRIBUTION.md"
            shutil.copy(credit, output / (prefix + credit.name))
            for group, folder in (("game", game), ("gis", gis)):
                files = {
                    p.name: p
                    for p in sorted(folder.iterdir())
                    if p.is_file() and p.name != "manifest.json"
                }
                packed = game_files(files, Path(tmp)) if group == "game" else files
                archive(
                    output / f"{prefix}{group}.zip",
                    {**common, "ATTRIBUTION.md": credit, **packed},
                    site,
                )
                for name, file in files.items():
                    image = bool(re.fullmatch(r"[0-9a-f]{64}\.(jpg|png)", name))
                    filename = name if image else prefix + name
                    if image:
                        assert file.stem == info(file)["sha256"]
                    shutil.copyfile(file, output / filename)
                    assert file.stem not in assets
                    assets[file.stem] = {
                        **info(file),
                        "format": file.suffix[1:],
                        "url": base + filename,
                        "group": group,
                        "dependencies": [],
                    }
                    if image:
                        assets[file.stem]["runtime_only"] = True
                    if name.endswith("-shared.glb"):
                        assets[file.stem]["runtime_only"] = True
                        assets[file.stem]["dependencies"] = [
                            {"parcel": site["id"], "asset": Path(texture).stem}
                            for texture in shared.verify(file)
                        ]
            gameplay.catalog(assets, site["id"])
            for key in assets:
                if key + "-shared" in assets:
                    assets[key]["runtime"] = key + "-shared"
            for key in ("scene", "intersection"):
                if key in assets:
                    manifest = json.loads((game / f"{key}.json").read_text())
                    assets[key]["dependencies"] = [
                        {"parcel": m["parcel"], "asset": m["asset"]}
                        for m in manifest["members"]
                    ]
            for key, links in interiors.items():
                assets[key]["interiors"] = links
            catalog["parcels"][site["id"]] = {
                **site,
                "assets": assets,
                "bounds": bounds,
                "file_prefix": prefix,
                "attribution": base + prefix + credit.name,
            }
        shutil.copy(ROOT / "LICENSE", output)
        (output / "catalog.json").write_text(json.dumps(catalog, indent=2) + "\n")
        sums = [info(p)["sha256"] + "  " + p.name for p in sorted(output.iterdir())]
        (output / "SHA256SUMS").write_text("\n".join(sums) + "\n")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir=ROOT) as tmp:
        release(sys.argv[1], Path(tmp))
        dest = ROOT / "dist"
        dest.mkdir(exist_ok=True)
        for item in Path(tmp).iterdir():
            item.replace(dest / item.name)
        for obsolete in [
            "scene.glb",
            "intersection.glb",
            *(f"{key}-scene.glb" for key in SITES),
        ]:
            (dest / obsolete).unlink(missing_ok=True)
