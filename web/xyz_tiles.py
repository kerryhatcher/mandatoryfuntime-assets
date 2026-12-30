"""Render native 256px PNG XYZ tiles directly from the staged parcel meshes."""

from collections import OrderedDict, defaultdict, deque
from concurrent.futures import ThreadPoolExecutor
from hashlib import file_digest, sha256
from pathlib import Path
import argparse
import json
import math
import os

import moderngl as gl
import numpy as np
from PIL import Image
from pyproj import Transformer

import thumbs
from tiles import pixel, TILE_SIZE, digest, MIN_ZOOM

NATIVE_ZOOM = 23
BLOCK_ZOOM = 20
BLOCK_SIZE = TILE_SIZE * 2 ** (NATIVE_ZOOM - BLOCK_ZOOM)
WORLD = 2 * math.pi * 6378137
VERSION = "native-xyz-png-v1"
ROOT = thumbs.root.parent / "target/map-tiles"


def tile_path(root, z, x, y):
    return root / str(z) / str(x) / f"{y}.png"


def put_tile(root, z, x, y, tile):
    if not tile.getchannel("A").getbbox():
        return None
    path = tile_path(root, z, x, y)
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(".tmp")
    tile.save(temporary, format="PNG", compress_level=1)
    temporary.replace(path)
    return f"{x}/{y}"


def encode_block(root, x, y, rgba):
    image = Image.frombytes("RGBA", (BLOCK_SIZE, BLOCK_SIZE), rgba).transpose(
        Image.Transpose.FLIP_TOP_BOTTOM
    )
    levels = {}
    for z in range(NATIVE_ZOOM, BLOCK_ZOOM - 1, -1):
        count = 2 ** (z - BLOCK_ZOOM)
        scaled = image if z == NATIVE_ZOOM else image.resize(
            (TILE_SIZE * count, TILE_SIZE * count), Image.Resampling.LANCZOS
        )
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
    return put_tile(root, z, x, y, mosaic.resize(
        (TILE_SIZE, TILE_SIZE), Image.Resampling.LANCZOS
    ))


class Renderer:
    def __init__(self):
        self.ctx = thumbs.ctx
        self.ctx.enable(gl.DEPTH_TEST)
        self.program = self.ctx.program(
            vertex_shader="""#version 330
in vec3 position;
in vec3 rgb;
uniform vec2 center;
uniform float half_width;
out vec3 color;
void main() {
    gl_Position=vec4((position.xy-center)/half_width,-position.z/1000.,1.);
    color=rgb;
}
""",
            fragment_shader="""#version 330
in vec3 color;
out vec4 pixel;
void main(){pixel=vec4(pow(max(color,vec3(0.)),vec3(.4545)),1.);}
""",
        )
        self.color = self.ctx.renderbuffer((BLOCK_SIZE, BLOCK_SIZE), components=4, samples=4)
        self.depth = self.ctx.depth_renderbuffer((BLOCK_SIZE, BLOCK_SIZE), samples=4)
        self.msaa = self.ctx.framebuffer(self.color, self.depth)
        self.fb = self.ctx.simple_framebuffer((BLOCK_SIZE, BLOCK_SIZE), components=4)
        self.cache = OrderedDict()
        self.cache_bytes = 0
        self.project = Transformer.from_crs(4326, 3857, always_xy=True)
        self.anchor = self.project.transform(-83.638, 32.838)

    def geometry(self, ident):
        if ident in self.cache:
            entry = self.cache.pop(ident)
            self.cache[ident] = entry
            return entry[0]
        site = thumbs.sites[ident]
        scene = thumbs.release / site["assets"]["scene"]["url"].split("/")[-1]
        xyz, colors, _ = thumbs.scene_geometry(scene)
        lon, lat = thumbs.projection(site)(xyz[:, 0], xyz[:, 2])
        east, north = self.project.transform(lon, lat)
        vertices = np.column_stack((east - self.anchor[0], north - self.anchor[1], xyz[:, 1], colors)).astype("f4")
        buffer = self.ctx.buffer(vertices)
        vao = self.ctx.simple_vertex_array(self.program, buffer, "position", "rgb")
        self.cache[ident] = (vao, buffer, vertices.nbytes)
        self.cache_bytes += vertices.nbytes
        while self.cache_bytes > 768 * 1024**2 and len(self.cache) > 1:
            _, (old_vao, old_buffer, size) = self.cache.popitem(last=False)
            old_vao.release()
            old_buffer.release()
            self.cache_bytes -= size
        return vao

    def render(self, x, y, entries):
        width = WORLD / 2**BLOCK_ZOOM
        center = ((x + .5) * width - WORLD / 2 - self.anchor[0],
                  WORLD / 2 - (y + .5) * width - self.anchor[1])
        self.msaa.use()
        self.msaa.clear(0, 0, 0, 0)
        self.program["center"].value = center
        self.program["half_width"].value = width / 2
        for ident in entries:
            self.geometry(ident).render()
        self.ctx.copy_framebuffer(self.fb, self.msaa)
        return self.fb.read(components=4)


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


def build(root=ROOT):
    root.mkdir(parents=True, exist_ok=True)
    imagery = json.loads((thumbs.satellite_dir / "index.json").read_text())
    expected = {ident for ident, site in thumbs.sites.items() if "scene" in site["assets"]}
    if set(imagery) != expected:
        raise ValueError("Render the complete staged scene catalog first")
    block_sites = defaultdict(list)
    areas = {}
    for ident, entry in imagery.items():
        (s, w), (n, e) = entry["bounds"]
        left, top = pixel(w, n, BLOCK_ZOOM)
        right, bottom = pixel(e, s, BLOCK_ZOOM)
        areas[ident] = (right - left) * (bottom - top)
        for x in range(math.floor(left / TILE_SIZE), math.ceil(right / TILE_SIZE)):
            for y in range(math.floor(top / TILE_SIZE), math.ceil(bottom / TILE_SIZE)):
                block_sites[x, y].append(ident)
    for entries in block_sites.values():
        entries.sort(key=lambda ident: (areas[ident], ident))

    cache_path = root / "block-cache.json"
    old = json.loads(cache_path.read_text()) if cache_path.exists() else {}
    blocks = {}
    pending = deque()
    renderer = Renderer()
    print(f"Rendering {len(block_sites)} blocks at native zoom {NATIVE_ZOOM}", flush=True)

    def harvest():
        key, signature, job = pending.popleft()
        blocks[key] = {"fingerprint": signature, "levels": job.result()}
        if len(blocks) % 100 == 0:
            atomic_json(cache_path, {**old, **blocks})
            print(f"Blocks {len(blocks)}/{len(block_sites)}", flush=True)

    with ThreadPoolExecutor(max_workers=min(12, os.cpu_count() or 1)) as pool:
        for (x, y), entries in sorted(block_sites.items()):
            key = f"{x}/{y}"
            signature = digest([VERSION, key, [(ident, imagery[ident]["fingerprint"]) for ident in entries]])
            cached = old.get(key, {})
            if cached.get("fingerprint") == signature and all(
                tile_path(root, int(z), *map(int, tile.split("/"))).is_file()
                for z, tiles in cached["levels"].items() for tile in tiles
            ):
                blocks[key] = cached
                continue
            rgba = renderer.render(x, y, entries)
            pending.append((key, signature, pool.submit(encode_block, root, x, y, rgba)))
            if len(pending) >= 12:
                harvest()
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
