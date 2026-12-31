"""Small source-outline overlays for the registry, independent of a region build."""

import json
from functools import cache
from tempfile import TemporaryDirectory
from pathlib import Path

import inventory as inv
import numpy as np
import pack
import regional
import shapely as sh
from terrain import read_grid

GROUND = inv.RUST / "data/ground"


@cache
def elevations():
    tiles = json.loads((GROUND / "tiles.json").read_bytes())
    return sorted(
        (entry["grid"], file)
        for file, entry in tiles.items()
        if file.startswith(("1m/", "10m/"))
    )


@cache
def samples(file):
    raw = read_grid(GROUND / file)
    w, h = np.frombuffer(raw, "<i4", count=2, offset=12)
    return np.frombuffer(raw, "<i2", offset=20).reshape(h, w)


def ground(point):
    """Nearest available source sample at an interior point, before grading."""
    px, pz = point.coords[0]
    for (step, x, z), file in elevations():
        i, j = round(px / step) - x, round(pz / step) - z
        if i < 0 or j < 0:
            continue
        grid = samples(file)
        if i < grid.shape[1] and j < grid.shape[0]:
            return (int(grid[j, i]) - 5) / 100
    raise ValueError(f"No terrain at {point}")


def vectors(records):
    features = []
    for key, (r, shape) in records.items():
        props = {k: r[k] for k in ("src", "height", "rise", "parent") if k in r}
        if "height" not in props:
            props["source_y"] = ground(shape.representative_point())
        f = pack.footprint(key, r["kind"], shape, **props)
        features.append(f)
    bounds = sh.total_bounds(
        [sh.geometry.shape(f["geometry"]) for f in features]
    ).tolist()
    return bounds, dict(type="FeatureCollection", features=features)


def prepare():
    public = inv.ROOT / "web/public"
    public.mkdir(exist_ok=True)
    index = {layer: [] for layer in inv.LAYERS}
    with TemporaryDirectory(dir=public) as tmp:
        dest = Path(tmp) / "regions"
        dest.mkdir()
        for name, info in regional.catalog().items():
            if not info["active"]:
                continue
            bounds, data = vectors(regional.load(name, info))
            pack.save(dest / (name + ".json"), data)
            index[regional.coords(name)[0]].append(dict(id=name, bounds=bounds))
        pack.save(dest / "index.json", index)
        pack.replace_folder(dest, public / "regions")


if __name__ == "__main__":
    prepare()
