"""Select complete regional tiles and stream native squares to the mesh generator."""

import json
import math
import os
import re
import subprocess
from collections import defaultdict
from functools import cache
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory

import inventory as inv
import shapely as sh
from exteriors import export as meshes

TILE = re.compile(r"(buildings|landcover)-x(-?\d+)-z(-?\d+)")
FEATURE = re.compile(r"(building|cover)-[a-f0-9]{16}(?:-\d+)?")
OUT = inv.ROOT / "target/game"
DIST = inv.ROOT / "dist"
LEVELS = {
    "wood": -6,
    "park": -6,
    "grass": -6,
    "water": -5,
    "pool": -5,
    "paved": -8,
    "lot": -4,
    "dirt": -7,
}


def coords(name):
    m = TILE.fullmatch(name)
    if not m:
        raise ValueError(f"Bad region ID {name}")
    return m[1], int(m[2]), int(m[3])


def catalog():
    files = inv.source_hashes()
    tiles = {}
    for layer in inv.LAYERS:
        index = json.loads((inv.ROOT / layer / inv.SCOPE / "index.json").read_bytes())
        if (
            index["schema"],
            index["game_commit"],
            index["tile_size_m"],
            index["sources"],
        ) != ("mft-region/1", inv.COMMIT, 1000, files):
            raise ValueError(
                "Map inputs changed. Stage and review a regional inventory refresh."
            )
        for name, info in index["tiles"].items():
            group, x, z = coords(name)
            if (
                group != layer
                or not (-11 <= x <= 10 and -11 <= z <= 10)
                or name != inv.tile_name(layer, x, z)
            ):
                raise ValueError(name)
            if info["active"] or layer == "landcover":
                tiles[name] = info
    return tiles


@cache
def source(file):
    if Path(file).name != file or not file.endswith(".txt"):
        raise ValueError(file)
    return (inv.MAP / file).read_text().splitlines()


def load(name, info):
    layer, x, z = coords(name)
    f = inv.ROOT / layer / inv.SCOPE / "tiles" / (name + ".jsonl")
    data = f.read_bytes() if f.exists() else b""
    if sha256(data).hexdigest() != info["sha256"]:
        raise ValueError(f"Bad recipe digest {name}")
    changes = inv.overrides(layer)
    result = {}
    for line in data.splitlines():
        rec = json.loads(line)
        if "reason" in rec:
            continue
        fid = rec["id"]
        file, num = rec["src"]
        text = source(file)[num - 1]
        if (
            fid != inv.feature_id(text, 0, changes)
            or fid in result
            or ("native" in rec) != (layer == "buildings")
        ):
            raise ValueError(f"Wrong feature {fid}")
        kind, pts = inv.decode(text)
        shape = sh.Polygon(rec.get("fit", pts))
        if kind != rec["kind"] or (
            inv.owner(shape.bounds) != (x, z) and "parent" not in rec
        ):
            raise ValueError(f"Misplaced feature {fid}")
        result[fid] = (rec, shape)
    if len(result) != info["active"]:
        raise ValueError(name)
    return result


def select(tiles, layer, ids, all_tiles):
    if all_tiles and ids:
        raise ValueError("Choose a selection or --all")
    subset = {
        name: info
        for name, info in tiles.items()
        if not layer or name.startswith(layer + "-")
    }
    if all_tiles:
        return list(subset)
    if not ids:
        return [
            inv.tile_name(k, *t)
            for t in inv.PILOT
            for k in inv.LAYERS
            if not layer or layer == k
        ]
    for key in ids:
        if key not in subset:
            raise ValueError(f"Unknown regional tile {key}")
    return list(dict.fromkeys(ids))


def cover_parts(shape):
    """Convert holes into positive rings accepted by the Rust terrain clipper."""
    if shape.is_empty or shape.area == 0:
        return
    if shape.geom_type != "Polygon":
        for item in shape.geoms:
            yield from cover_parts(item)
    elif shape.interiors:
        yield from cover_parts(sh.constrained_delaunay_triangles(shape))
    else:
        yield list(sh.orient_polygons(shape).exterior.coords)[:-1]


def requests(name, features):
    layer, x, z = coords(name)
    batches = defaultdict(list)
    if layer == "buildings":
        for fid, (r, _) in features.items():
            a, b, i = r["native"]
            batches[a, b].append([i, fid])
        for tile, ids in sorted(batches.items()):
            yield dict(tile=tile, buildings=sorted(ids))
        return
    extent = inv.square(x, z)
    used = defaultdict(list)
    for fid, (r, poly) in features.items():
        kind = r["kind"]
        if not extent.covers(poly):
            raise ValueError(f"Cover crosses distribution edge: {fid}")
        previous = used[LEVELS[kind]]
        shape = poly
        for other in previous:
            if shape.intersects(other) and not shape.touches(other):
                shape = shape.difference(other)
        previous.append(poly)
        if shape.is_empty:
            continue
        a, b, c, d = shape.bounds
        native = (math.floor((a + c) / 500), math.floor((b + d) / 500))
        batches[native].append([fid, kind, list(cover_parts(shape))])
    for i in range(max(-41, 4 * x), min(41, 4 * x + 4)):
        for j in range(max(-41, 4 * z), min(41, 4 * z + 4)):
            yield dict(tile=[i, j], base=True, areas=batches.pop((i, j), []))
    if batches:
        raise ValueError(f"Unassigned polygons {name}")


def generate(binary, jobs):
    """One process, one square in memory. Remove raw files after each handshake."""
    with (
        TemporaryDirectory() as tmp,
        subprocess.Popen(
            [binary, "--region"],
            env=dict(os.environ, MFT_OUTPUT=tmp),
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
        ) as proc,
    ):
        try:
            for i, (name, request) in enumerate(jobs):
                proc.stdin.write((inv.compact(request) + "\n").encode())
                proc.stdin.flush()
                if proc.stdout.readline().strip() != str(i).encode():
                    raise RuntimeError(f"Failed batch {name} {request['tile']}")
                path = Path(tmp) / str(i)
                _, groups = meshes.read(path)
                path.unlink()
                yield name, request["tile"], groups
        finally:
            proc.stdin.close()
        if proc.wait():
            raise RuntimeError("Mesh generator failed")
