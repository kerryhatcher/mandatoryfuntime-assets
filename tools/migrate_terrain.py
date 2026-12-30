"""Import the legacy game tiles from a checkout, or verify the committed COGs."""

import argparse
import json
from hashlib import sha256
from pathlib import Path

import numpy as np
import rasterio
from affine import Affine
from terrain import cog, grid_transform, read_grid, write_grid

ROOT = Path(__file__).resolve().parents[1]
GROUND = Path("tools/exteriors/rust/data/ground")


def convert(source):
    tiles = {}
    for path in sorted((source / GROUND).glob("*/*.bin")):
        raw = path.read_bytes()
        key = path.relative_to(source / GROUND).with_suffix(".tif")
        dst = ROOT / GROUND / key
        dst.parent.mkdir(exist_ok=True, parents=True)
        tile = tiles[key.as_posix()] = dict(sha256=sha256(raw).hexdigest())
        if key.parent.name == "tracks":
            # Sparse 5 x 5 metre squares. Only the order and coordinates go
            # into the index; all elevations are stored in the raster.
            rows = np.frombuffer(raw, "<i2").reshape(-1, 27)
            coords = rows[:, :2].astype(int)
            x, z = coords.min(axis=0)
            w, h = (coords.max(axis=0) - [x, z] + 1) * 5
            data = np.full((h, w), -32768, dtype="<i2")
            for a, b, *values in rows.tolist():
                i, j = (a - x) * 5, (b - z) * 5
                data[j : j + 5, i : i + 5] = np.reshape(values, (5, 5))
            tile["squares"] = coords.tolist()
            tile["grid"] = [1, int(x) * 5, int(z) * 5]
            cog(
                dst,
                data,
                grid_transform(*tile["grid"]),
                nodata=-32768,
                SOURCE_SHA256=tile["sha256"],
            )
        else:
            write_grid(dst, raw)
            with rasterio.open(dst) as src:
                tile["grid"] = [
                    int(src.tags()[k]) for k in ("STEP_M", "FIRST_X", "FIRST_Z")
                ]
    if len(tiles) != 146:
        raise ValueError("Expected all 146 legacy terrain tiles")
    (ROOT / GROUND / "tiles.json").write_text(json.dumps(tiles, sort_keys=True) + "\n")
    for pack in ("Q073-0648", "Q073-0248", "Q073-0606"):
        folder = Path("parcels/us/ga/bibb") / pack
        write_grid(
            ROOT / folder / "ground.tif", (source / folder / "ground.bin").read_bytes()
        )


def verify():
    tiles = json.loads((ROOT / GROUND / "tiles.json").read_text())
    assert {
        p.relative_to(ROOT / GROUND).as_posix() for p in (ROOT / GROUND).glob("*/*.tif")
    } == tiles.keys()
    for key, tile in tiles.items():
        path = ROOT / GROUND / key
        with rasterio.open(path) as src:
            assert src.tags(ns="IMAGE_STRUCTURE")["LAYOUT"] == "COG"
            assert src.compression.name.lower() == "zstd"
            assert src.scales == (0.01,) and src.offsets == (-0.05,)
            assert src.crs.to_epsg() == 4326
            assert src.transform.almost_equals(
                grid_transform(*tile["grid"]) @ Affine.translation(-0.5, -0.5), 1e-11
            )
            if "squares" in tile:
                _, x, z = tile["grid"]
                data = src.read(1, masked=True)
                assert data.count() == 25 * len(tile["squares"])
                rows = []
                for a, b in tile["squares"]:
                    i, j = a * 5 - x, b * 5 - z
                    rows.append([a, b, *data[j : j + 5, i : i + 5].ravel()])
                raw = np.array(rows, dtype="<i2").tobytes()
            else:
                raw = read_grid(path)
            assert sha256(raw).hexdigest() == tile["sha256"], key
    for path in (ROOT / "parcels").rglob("ground.tif"):
        assert (
            sha256(read_grid(path)).hexdigest()
            == json.loads((path.parent / "manifest.json").read_text())["crop_sha256"]
        )
    print(f"Verified {len(tiles)} regional tiles and pinned parcel grids")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--from-checkout", type=Path)
    args = parser.parse_args()
    if args.from_checkout:
        convert(args.from_checkout)
    verify()
