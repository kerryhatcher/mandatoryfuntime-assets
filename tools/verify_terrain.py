"""Check the actual staged parcel artifacts, independent of the exporter."""

import json
from collections import Counter
from pathlib import Path

import numpy as np
import rasterio
import trimesh as tm
import shapely as sh
from shapely.affinity import affine_transform
from shapely.geometry import shape
from terrain import GAME_TO_WGS

ROOT = Path(__file__).resolve().parents[1] / "web/release"


def compare_mesh(path, src, data, origin):
    x, z = (int(src.tags()[k]) for k in ("FIRST_X", "FIRST_Z"))
    np.testing.assert_allclose(src.xy(0, 0), GAME_TO_WGS @ (x, z), atol=1e-10, rtol=0)
    model = tm.load_scene(path, process=False).to_geometry()
    u, y, v = model.vertices.T
    cols, rows = u + origin[0] - x, v + origin[1] - z
    i, j = np.rint(cols).astype(int), np.rint(rows).astype(int)
    # The clipped edges add off-grid vertices. Compare all remaining shared
    # samples, including vertices in coarse regions, to within 0.1 mm.
    match = (np.abs(i - cols) < 1e-7) & (np.abs(j - rows) < 1e-7)
    valid = match & ~data.mask[j, i]
    np.testing.assert_allclose(data[j[valid], i[valid]], y[valid], atol=1e-4, rtol=0)
    return int(valid.sum())


def check_site(key, meta, assets, contours):
    """Compare the released ground and contours to the authored polygon in metres."""
    features = json.loads(assets["site-boundary"].read_bytes())["features"]
    assert len(features) == 1 and features[0]["id"] == key, key
    transform = (~GAME_TO_WGS).to_shapely()
    land = affine_transform(shape(features[0]["geometry"]), transform)
    assert land.is_valid and land.area > 0, key
    model = tm.load_scene(assets["terrain"], process=False).to_geometry()
    vertices = model.vertices[:, [0, 2]] + meta["origin_game_xz"]
    # The original intersection uses a local State Plane tangent. Allow
    # centimetre-scale projection differences and float32 rounding at edges.
    outer = land.buffer(0.02)
    assert sh.intersects_xy(outer, *vertices.T).all(), key
    area = model.area_faces @ model.face_normals[:, 1]
    np.testing.assert_allclose(area, land.area, rtol=1e-4, err_msg=key)
    for line in contours:
        assert outer.covers(affine_transform(line, transform)), key


def check():
    catalog = json.loads((ROOT / "catalog.json").read_bytes())["parcels"]
    checked = total = 0
    kinds = Counter()
    for key, meta in catalog.items():
        assets = {k: ROOT / v["url"].split("/")[-1] for k, v in meta["assets"].items()}
        with rasterio.open(assets["game-height"]) as src:
            data = src.read(1, masked=True)
            assert src.tags(ns="IMAGE_STRUCTURE")["LAYOUT"] == "COG", key
            assert src.compression.name == "zstd" and src.nodata == -9999, key
            assert data.count() and np.isfinite(data.compressed()).all(), key
            total += data.count()
            kinds[meta.get("terrain_coverage", "parcel")] += 1
            # The original three projected grids and clipped edges are
            # checked against their interpolation in tools/release.py.
            if "module" in meta:
                checked += compare_mesh(
                    assets["terrain"], src, data, meta["origin_game_xz"]
                )
        contours = [
            shape(f["geometry"])
            for f in json.loads(assets["contours"].read_bytes())["features"]
        ]
        assert all(line.is_valid for line in contours), key
        if meta.get("terrain_coverage") == "site-boundary":
            check_site(key, meta, assets, contours)
    print(
        f"Verified {len(catalog)} COGs ({dict(kinds)}), {total} heights and {checked} shared mesh samples"
    )


if __name__ == "__main__":
    check()
