"""Build and check a tagged Washington Park release without network or database access."""

import hashlib
import json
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
import park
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


def validate(game, gis, meta):
    for file in game.glob("*.glb"):
        scene = trimesh.load_scene(file, process=False)
        assert scene.geometry and np.isfinite(scene.bounds).all()
    scene = trimesh.load_scene(game / "scene.glb", process=False)
    nodes = set(scene.graph.nodes_geometry)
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
    water = {node for node in nodes if node.endswith(".water")}
    assert "stream.water" in water
    for child in water:
        parent = child.removesuffix(".water")
        assert scene.graph.transforms.parents[child] == parent
        standalone = trimesh.load_scene(game / f"{parent}.glb", process=False)
        assert child in standalone.graph.nodes_geometry
    nodes -= water
    assert nodes == {p.stem for p in game.glob("*.glb")} - {"scene"}
    for name, count in [
        ("parcel", 1),
        ("footprints", 0),
        ("modeled-buildings", 1),
        ("objects", len(nodes) - 1),
        ("crossings", 1),
        ("contours", None),
    ]:
        features = json.loads((gis / f"{name}.geojson").read_text())["features"]
        assert all(shape(f["geometry"]).is_valid for f in features)
        with fiona.open(gis / "park.gpkg", layer=name) as layer:
            assert layer.crs.to_epsg() == 2240 and len(layer) == len(features)
            assert len(layer) == count if count is not None else len(layer) > 0
    x, z, grid, transform = park.grid(PACK, meta)
    with rasterio.open(gis / "game-height.tif") as src:
        assert src.crs.to_epsg() == 2240 and src.nodata == -9999
        data = src.read(1, masked=True)
        assert data.count() > 5000 and data.mask.any()
        assert np.array_equal(data.compressed(), grid[~data.mask].astype("float32"))
        assert np.allclose(src.xy(0, 0), transform * (x, z), rtol=0, atol=0.001)
        model = trimesh.load_scene(game / "terrain.glb", process=False).to_geometry()
        vx, y, vz = model.vertices.T
        ox, oz = meta["origin_game_xz"]
        expected = park.interpolate(grid, vx + ox - x, vz + oz - z)
        assert np.max(abs(y - expected)) < 0.0001
    raw, _ = objects.collect()
    surface_nodes = sorted({name for name, _, _, _ in raw["surfaces"]})
    by_layer = defaultdict(sh.Polygon)
    for name in surface_nodes:
        matrix, geom_name = scene.graph[name]
        surf = scene.geometry[geom_name].copy().apply_transform(matrix)
        tris = surf.vertices[surf.faces]
        ground_y = park.interpolate(grid, tris[:, :, 0] + ox - x, tris[:, :, 2] + oz - z)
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
        game, gis = Path(tmp) / "game", Path(tmp) / "gis"
        game.mkdir()
        gis.mkdir()
        bounds = park.build(PACK, meta, game, gis)
        validate(game, gis, meta)
        if (game / "parcel-index.json").read_bytes() != (PACK / "parcel-index.json").read_bytes():
            raise ValueError("Refresh parcel-index.json from target/game after just export")
        common = {
            "LICENSE": ROOT / "LICENSE",
            "ATTRIBUTION.md": PACK / "ATTRIBUTION.md",
            "README.md": ROOT / "README.md",
        }
        sources = [
            PACK / name
            for name in (
                "ground.bin",
                "manifest.json",
                "parcel.geojson",
                "parcel-index.json",
                "ATTRIBUTION.md",
            )
        ]
        sources.extend(
            TOOLS / name
            for name in (
                "park.py",
                "objects.py",
                "snapshot.py",
                "pyproject.toml",
                "uv.lock",
                "export.py",
            )
        )
        sources.extend((PACK / "geometry").glob("*.rs"))
        sources.extend((TOOLS / "geometry/src").glob("*.rs"))
        sources.extend([TOOLS / "geometry/Cargo.toml", TOOLS / "geometry/Cargo.lock"])
        archive(
            output / "source.zip",
            {**common, **{str(p.relative_to(ROOT)): p for p in sources}},
            meta,
        )
        assets = {}
        for folder in [game, gis]:
            archive(
                output / f"{folder.name}.zip",
                {**common, **{p.name: p for p in folder.iterdir()}},
                meta,
            )
            for file in sorted(folder.iterdir()):
                shutil.copyfile(file, output / file.name)
                assert file.stem not in assets
                assets[file.stem] = {
                    **info(file),
                    "format": file.suffix[1:],
                    "url": base + file.name,
                    "group": folder.name,
                    "dependencies": [],
                }
        shutil.copy(PACK / "ATTRIBUTION.md", output)
        shutil.copy(ROOT / "LICENSE", output)
        parcel = {
            **meta,
            "assets": assets,
            "bounds": bounds,
            "attribution": base + "ATTRIBUTION.md",
        }
        catalog = {"schema": 1, "parcels": {meta["id"]: parcel}}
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
