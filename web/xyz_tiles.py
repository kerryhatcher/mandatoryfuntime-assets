"""Render native 256px PNG XYZ tiles directly from the staged parcel meshes."""

from collections import OrderedDict, defaultdict, deque
from concurrent.futures import ThreadPoolExecutor
from hashlib import file_digest, sha256
from pathlib import Path
import argparse
import json
import math
import os

import numpy as np
from PIL import Image
from pyproj import Transformer

import thumbs
from render_coverage import occupied
from vulkan_renderer import frame_image, native, Renderer as VulkanRenderer
from tiles import pixel, TILE_SIZE, digest, MIN_ZOOM

NATIVE_ZOOM = 23
BLOCK_ZOOM = 20
BLOCK_SIZE = TILE_SIZE * 2 ** (NATIVE_ZOOM - BLOCK_ZOOM)
WORLD = 2 * math.pi * 6378137
PNG_MODE = os.environ.get("MFT_PNG_MODE", "publish")
if PNG_MODE not in ("publish", "fast"):
    raise ValueError("MFT_PNG_MODE must be publish or fast")
VERSION = "native-xyz-fir-v2-" + PNG_MODE
ROOT = thumbs.root.parent / "target/map-tiles"


def tile_path(root, z, x, y):
    return root / str(z) / str(x) / f"{y}.png"


def put_tile(root, z, x, y, tile):
    if not tile.getchannel("A").getbbox():
        return None
    path = tile_path(root, z, x, y)
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(".tmp")
    if PNG_MODE == "fast":
        temporary.write_bytes(native().fast_png(tile.tobytes(), tile.size))
    else:
        tile.save(temporary, format="PNG", compress_level=1)
    temporary.replace(path)
    return f"{x}/{y}"


def encode_block(root, x, y, rgba):
    levels = {}
    for z in range(NATIVE_ZOOM, BLOCK_ZOOM - 1, -1):
        count = 2 ** (z - BLOCK_ZOOM)
        scaled = frame_image(rgba, (BLOCK_SIZE, BLOCK_SIZE), (TILE_SIZE * count,) * 2)
        keys = []
        for dx in range(count):
            for dy in range(count):
                tile = scaled.crop((dx * TILE_SIZE, dy * TILE_SIZE,
                                    (dx + 1) * TILE_SIZE, (dy + 1) * TILE_SIZE))
                key = put_tile(root, z, x * count + dx, y * count + dy, tile)
                if key is not None:
                    keys.append(key)
        levels[str(z)] = keys
    return levels


def encode_parent(root, z, x, y, children):
    mosaic = Image.new("RGBA", (TILE_SIZE * 2, TILE_SIZE * 2))
    for dx, dy in children:
        with Image.open(tile_path(root, z + 1, x * 2 + dx, y * 2 + dy)) as im:
            mosaic.paste(im, (dx * TILE_SIZE, dy * TILE_SIZE))
    size = (TILE_SIZE, TILE_SIZE)
    data = native().resize(mosaic.tobytes(), mosaic.size, size)
    return put_tile(root, z, x, y, Image.frombytes("RGBA", size, data))


PROJECT = Transformer.from_crs(4326, 3857, always_xy=True)
ANCHOR = PROJECT.transform(-83.638, 32.838)


def projected(xyz, project):
    lon, lat = project(xyz[:, 0], xyz[:, 2])
    east, north = PROJECT.transform(lon, lat)
    return (east - ANCHOR[0]).astype("f4"), (north - ANCHOR[1]).astype("f4")


def block_meshes(source):
    site, scene, local, _ = source
    project = thumbs.projection(site, local=local)
    width = WORLD / 2**BLOCK_ZOOM
    for matrix, mesh, _ in thumbs.geometry(scene, np.eye(4), local=local):
        xyz = thumbs.trimesh.transform_points(mesh.vertices, matrix)
        east, north = projected(xyz, project)
        yield ((east.astype(float) + ANCHOR[0] + WORLD / 2) / width,
               (WORLD / 2 - ANCHOR[1] - north.astype(float)) / width, mesh.faces)


class Renderer:
    def __init__(self, sources):
        self.sources = sources
        self.device = VulkanRenderer()
        self.keys = {ident: i for i, ident in enumerate(sources, start=1)}
        self.cache = OrderedDict()
        self.cache_bytes = 0


    def geometry(self, ident):
        if ident in self.cache:
            self.cache.move_to_end(ident)
            return self.keys[ident]
        site, scene, local, _ = self.sources[ident]
        xyz, colors, _ = thumbs.scene_geometry(scene, local=local)
        east, north = projected(xyz, thumbs.projection(site, local=local))
        vertices = np.column_stack((east, north, xyz[:, 1], colors)).astype("f4")
        self.device.upload(self.keys[ident], vertices)
        self.cache[ident] = vertices.nbytes
        self.cache_bytes += vertices.nbytes
        return self.keys[ident]

    def submit(self, x, y, entries):
        width = WORLD / 2**BLOCK_ZOOM
        center = ((x + .5) * width - WORLD / 2 - ANCHOR[0],
                  WORLD / 2 - (y + .5) * width - ANCHOR[1])
        # Do not evict any of this block's meshes until the draw is submitted.
        ids = [self.geometry(ident) for ident in entries]
        self.device.submit(
            (BLOCK_SIZE, BLOCK_SIZE), ids,
            tile_view=[*center, 2 / width, -0.001],
        )
        while self.cache_bytes > 768 * 1024**2 and len(self.cache) > 1:
            ident, size = self.cache.popitem(last=False)
            self.device.drop(self.keys[ident])
            self.cache_bytes -= size

    def receive(self):
        return self.device.receive()


def ranges(keys):
    by_x = defaultdict(list)
    for key in keys:
        x, y = map(int, key.split("/"))
        by_x[x].append(y)
    result = {}
    for x, values in sorted(by_x.items()):
        runs = []
        for y in sorted(set(values)):
            if runs and y == runs[-1][1] + 1:
                runs[-1][1] = y
            else:
                runs.append([y, y])
        result[str(x)] = runs
    return result


def atomic_json(path, value):
    temporary = path.with_suffix(".tmp")
    temporary.write_text(json.dumps(value, separators=(",", ":")))
    temporary.replace(path)


def schedule(root, imagery, sources):
    cache = root / "occupancy-cache.json"
    old = json.loads(cache.read_text()) if cache.exists() else {}
    current = {}
    block_sites = defaultdict(list)
    areas = {}
    for ident, entry in imagery.items():
        (s, w), (n, e) = entry["bounds"]
        left, top = pixel(w, n, BLOCK_ZOOM)
        right, bottom = pixel(e, s, BLOCK_ZOOM)
        areas[ident] = (right - left) * (bottom - top)
        x0, y0 = math.floor(left / TILE_SIZE), math.floor(top / TILE_SIZE)
        x1, y1 = math.ceil(right / TILE_SIZE), math.ceil(bottom / TILE_SIZE)
        if (x1 - x0) * (y1 - y0) <= 64:
            candidates = ((x, y) for x in range(x0, x1) for y in range(y0, y1))
        else:
            bounds = x0, y0, x1, y1
            # Two native pixels cover float32 center rounding and MSAA at city scale.
            margin = 2 / BLOCK_SIZE
            key = digest(["grid-v1", BLOCK_ZOOM, ANCHOR, margin, bounds, sources[ident][3]])
            record = old.get(ident, {})
            if record.get("key") != key:
                cells = occupied(bounds, block_meshes(sources[ident]), margin)
                record = {"key": key, "cells": cells}
            current[ident] = record
            candidates = record["cells"]
        for x, y in candidates:
            block_sites[x, y].append(ident)
    atomic_json(cache, current)
    for entries in block_sites.values():
        entries.sort(key=lambda ident: (areas[ident], ident))

    return block_sites


def build(root=ROOT):
    root.mkdir(parents=True, exist_ok=True)
    imagery = json.loads((thumbs.satellite_dir / "index.json").read_text())
    sources = thumbs.map_sources()
    if set(imagery) != set(sources):
        raise ValueError("Render the complete staged scene catalog first")
    block_sites = schedule(root, imagery, sources)
    cache_path = root / "block-cache.json"
    old = json.loads(cache_path.read_text()) if cache_path.exists() else {}
    blocks = {}
    pending = deque()
    renderer = None
    print(f"Rendering {len(block_sites)} blocks at native zoom {NATIVE_ZOOM}", flush=True)

    def harvest():
        key, signature, job = pending.popleft()
        blocks[key] = {"fingerprint": signature, "levels": job.result()}
        if len(blocks) % 100 == 0:
            atomic_json(cache_path, {**old, **blocks})
            print(f"Blocks {len(blocks)}/{len(block_sites)}", flush=True)

    in_flight = deque()
    # Bound raw RGBA data awaiting encoding to 192 MiB, plus two GPU readbacks.
    capacity = max(1, (192 * 1024**2) // (BLOCK_SIZE**2 * 4))
    workers = min(capacity, os.cpu_count() or 1)

    def enqueue_oldest():
        key, signature, x, y = in_flight.popleft()
        if len(pending) >= capacity:
            harvest()
        rgba = renderer.receive()
        pending.append((key, signature, pool.submit(encode_block, root, x, y, rgba)))

    with ThreadPoolExecutor(max_workers=workers) as pool:
        for (x, y), entries in sorted(block_sites.items()):
            key = f"{x}/{y}"
            signature = digest([VERSION, key, [(ident, sources[ident][3], imagery[ident]["fingerprint"]) for ident in entries]])
            cached = old.get(key, {})
            if cached.get("fingerprint") == signature and all(
                tile_path(root, int(z), *map(int, tile.split("/"))).is_file()
                for z, tiles in cached["levels"].items() for tile in tiles
            ):
                blocks[key] = cached
                continue
            if renderer is None:
                renderer = Renderer(sources)
            renderer.submit(x, y, entries)
            in_flight.append((key, signature, x, y))
            if len(in_flight) == 2:
                enqueue_oldest()
        while in_flight:
            enqueue_oldest()
        while pending:
            harvest()
        atomic_json(cache_path, blocks)

        levels = {str(z): set() for z in range(MIN_ZOOM, NATIVE_ZOOM + 1)}
        for entry in blocks.values():
            for z, tiles in entry["levels"].items():
                levels[z].update(tiles)
        parent_cache = root / "parent-cache.json"
        previous_parents = json.loads(parent_cache.read_text()) if parent_cache.exists() else {}
        parent_signatures = {}
        child_signatures = {key: entry["fingerprint"] for key, entry in blocks.items()
                            if key in levels[str(BLOCK_ZOOM)]}
        for z in range(BLOCK_ZOOM - 1, MIN_ZOOM - 1, -1):
            parents = defaultdict(list)
            for key in levels[str(z + 1)]:
                x, y = map(int, key.split("/"))
                parents[x // 2, y // 2].append((x % 2, y % 2, child_signatures[key]))
            next_signatures = {}
            futures = []
            for (x, y), children in parents.items():
                key = f"{x}/{y}"
                signature = digest([VERSION, z, key, sorted(children)])
                if previous_parents.get(str(z), {}).get(key) == signature and tile_path(root, z, x, y).is_file():
                    levels[str(z)].add(key)
                    next_signatures[key] = signature
                else:
                    futures.append((signature, pool.submit(encode_parent, root, z, x, y,
                                                            [(dx, dy) for dx, dy, _ in children])))
            for signature, future in futures:
                key = future.result()
                if key is not None:
                    levels[str(z)].add(key)
                    next_signatures[key] = signature
            parent_signatures[str(z)] = next_signatures
            child_signatures = next_signatures
        atomic_json(parent_cache, parent_signatures)

    # Remove previously published local tiles that no longer have coverage.
    index_path = root / "tilejson.json"
    if index_path.exists():
        previous = json.loads(index_path.read_text())
        for z, by_x in previous["coverage"].items():
            for x, intervals in by_x.items():
                for lo, hi in intervals:
                    for y in range(lo, hi + 1):
                        if f"{x}/{y}" not in levels.get(z, set()):
                            tile_path(root, int(z), int(x), y).unlink(missing_ok=True)

    # Standard TileJSON with a compact sparse coverage extension for the map.
    extent = [min(p["bounds"][0][1] for p in imagery.values()),
              min(p["bounds"][0][0] for p in imagery.values()),
              max(p["bounds"][1][1] for p in imagery.values()),
              max(p["bounds"][1][0] for p in imagery.values())]
    index = {
        "tilejson": "3.0.0",
        "name": "Mandatory Fun rendered satellite",
        "scheme": "xyz",
        "tiles": ["{z}/{x}/{y}.png"],
        "format": "png",
        "tileSize": TILE_SIZE,
        "minzoom": MIN_ZOOM,
        "maxzoom": NATIVE_ZOOM,
        "bounds": extent,
        "attribution": "Mandatory Fun rendered geometry",
        "coverage": {z: ranges(keys) for z, keys in levels.items()},
        "tile_count": sum(map(len, levels.values())),
    }
    # The CDN path must identify actual bytes even when another GPU or driver
    # produces slightly different anti-aliasing at otherwise identical inputs.
    content = sha256(VERSION.encode())
    for z, keys in sorted(levels.items(), key=lambda item: int(item[0])):
        for key in sorted(keys):
            content.update(f"{z}/{key}\0".encode())
            with tile_path(root, int(z), *map(int, key.split("/"))).open("rb") as tile:
                content.update(file_digest(tile, "sha256").digest())
    index["version"] = content.hexdigest()[:20]
    atomic_json(root / "tilejson.json", index)
    for z, keys in levels.items():
        print(f"Zoom {z}: {len(keys)} PNG tiles", flush=True)
    print(f"{index['tile_count']} PNG tiles, version {index['version']}", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT)
    args = parser.parse_args()
    build(args.output)
