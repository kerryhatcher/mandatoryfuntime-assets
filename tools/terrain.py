"""Game grid coordinates and lossless elevation storage."""

import math
import struct
from hashlib import sha256

import numpy as np
import rasterio
from affine import Affine

# Inverse of the pinned game's tools/usgs.py::to_block. Grid points are
# pixel centres. Preserve the rotation rather than resampling north-up.
EAST = 111320 * math.cos(math.radians(32.8372))
GAME_TO_WGS = (
    Affine.translation(-83.62823370, 32.83779450)
    @ Affine.scale(1 / EAST, 1 / 110900)
    @ Affine(0.81423298, 0.58053824, 0, -0.58053824, 0.81423298, 0)
    @ Affine.scale(1, -1)
    @ Affine.translation(-3.1, 3.1)
)
REFERENCE = "Game Y in metres, including GROUND_Y. No physical vertical datum."


def cog(path, data, centres, *, nodata, crs="EPSG:4326", **tags):
    integer = data.dtype == np.int16
    with rasterio.open(
        path,
        "w",
        driver="COG",
        height=data.shape[0],
        width=data.shape[1],
        count=1,
        dtype=data.dtype,
        crs=crs,
        nodata=nodata,
        transform=centres @ Affine.translation(-0.5, -0.5),
        compress="ZSTD",
        level=12 if integer else 7,
        blocksize=256,
        resampling="NEAREST",
        predictor="STANDARD" if integer else "FLOATING_POINT",
    ) as dst:
        dst.write(data, 1)
        if integer:
            dst.scales = (0.01,)
            dst.offsets = (-0.05,)
        dst.set_band_unit(1, "m")
        dst.update_tags(AREA_OR_POINT="Point", HEIGHT_REFERENCE=REFERENCE, **tags)


def grid_transform(step, x, z):
    return GAME_TO_WGS @ Affine.scale(step) @ Affine.translation(x, z)


def write_grid(path, raw):
    step, x, z, w, h = struct.unpack_from("<5i", raw)
    data = np.frombuffer(raw, "<i2", offset=20).reshape(h, w)
    cog(
        path,
        data,
        grid_transform(step, x, z),
        nodata=None,
        STEP_M=step,
        FIRST_X=x,
        FIRST_Z=z,
        SOURCE_SHA256=sha256(raw).hexdigest(),
    )


def read_grid(path):
    with rasterio.open(path) as src:
        tags = src.tags()
        step, x, z = (int(tags[k]) for k in ("STEP_M", "FIRST_X", "FIRST_Z"))
        header = struct.pack("<5i", step, x, z, src.width, src.height)
        raw = header + src.read(1).astype("<i2").tobytes()
        if sha256(raw).hexdigest() != tags["SOURCE_SHA256"]:
            raise ValueError(f"Source grid checksum mismatch: {path}")
        return raw
