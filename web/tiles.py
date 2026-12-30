"""Build a sparse XYZ Web Mercator pyramid from north-up parcel renders."""

import argparse
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from functools import lru_cache
from hashlib import sha256
import json
import math
import os
from pathlib import Path

from PIL import Image

PUBLIC = Path(__file__).resolve().parent / "public"
TILE_SIZE = 256
MIN_ZOOM = 10
MAX_ZOOM = 20
VERSION = "xyz-webp-v1"


def pixel(lon, lat, zoom):
    size = TILE_SIZE * 2**zoom
    return (
        (lon + 180) / 360 * size,
        (1 - math.asinh(math.tan(math.radians(lat))) / math.pi) / 2 * size,
    )


def digest(value):
    return sha256(json.dumps(value, separators=(",", ":")).encode()).hexdigest()[:20]


@dataclass(frozen=True)
class Source:
    path: Path
    bounds: tuple
    fingerprint: str

    @property
    def area(self):
        left, top, right, bottom = self.bounds
        return (right - left) * (bottom - top)


def sources(public, imagery):
    result = []
    for ident, entry in imagery.items():
        path = public / entry["image"].lstrip("/")
        (south, west), (north, east) = entry["bounds"]
        left, top = pixel(west, north, MAX_ZOOM)
        right, bottom = pixel(east, south, MAX_ZOOM)
        if not path.is_file() or not (left < right and top < bottom):
            raise ValueError(f"Missing or invalid parcel render: {ident}")
        fingerprint = digest(
            [ident, entry["bounds"], sha256(path.read_bytes()).hexdigest()]
        )
        result.append(Source(path, (left, top, right, bottom), fingerprint))
    # Broad terrain scenes form the backdrop; smaller sites sit above them.
    return sorted(result, key=lambda source: (-source.area, str(source.path)))


@lru_cache(maxsize=24)
def image(path):
    with Image.open(path) as original:
        return original.convert("RGBA")


def native_tile(x, y, entries):
    tile = Image.new("RGBA", (TILE_SIZE, TILE_SIZE))
    for source in entries:
        left, top, right, bottom = source.bounds
        original = image(source.path)
        sx = original.width / (right - left)
        sy = original.height / (bottom - top)
        patch = original.transform(
            tile.size,
            Image.Transform.AFFINE,
            (sx, 0, (x * TILE_SIZE - left) * sx,
             0, sy, (y * TILE_SIZE - top) * sy),
            resample=Image.Resampling.BICUBIC,
            fillcolor=(0, 0, 0, 0),
        )
        tile.alpha_composite(patch)
    return tile


def tile_path(directory, z, x, y):
    return directory / str(z) / str(x) / f"{y}.webp"


def parent_tile(directory, z, x, y, children):
    mosaic = Image.new("RGBA", (TILE_SIZE * 2, TILE_SIZE * 2))
    for dx, dy, _ in children:
        with Image.open(tile_path(directory, z + 1, x * 2 + dx, y * 2 + dy)) as child:
            mosaic.paste(child.convert("RGBA"), (dx * TILE_SIZE, dy * TILE_SIZE))
    return mosaic.resize((TILE_SIZE, TILE_SIZE), Image.Resampling.LANCZOS)


def build_tiles(public=PUBLIC, local=False):
    public = Path(public)
    imagery = json.loads((public / "satellite/index.json").read_text())
    local_index = public / "satellite/local-index.json"
    if local and local_index.is_file():
        for ident, entry in json.loads(local_index.read_text()).items():
            imagery.setdefault(ident, entry)
    directory = public / ("satellite-tiles-local" if local else "satellite-tiles")
    directory.mkdir(parents=True, exist_ok=True)
    index_path = directory / "index.json"
    cached = json.loads(index_path.read_text()) if index_path.exists() else {}
    old = cached.get("levels", {})
    old_empty = cached.get("empty", {})
    levels = {}
    empty = {}
    counts = defaultdict(int)
    image.cache_clear()

    def save(z, x, y, signature, render):
        key = f"{x}/{y}"
        path = tile_path(directory, z, x, y)
        if old.get(str(z), {}).get(key) == signature and path.is_file():
            return key, signature, "reused"
        if old_empty.get(str(z), {}).get(key) == signature:
            return key, signature, "empty"
        tile = render()
        if not tile.getchannel("A").getbbox():
            return key, signature, "empty"
        path.parent.mkdir(parents=True, exist_ok=True)
        temporary = path.with_suffix(".tmp")
        tile.save(temporary, format="WEBP", lossless=True, method=3)
        temporary.replace(path)
        return key, signature, "rendered"

    def collect(z, results):
        levels[str(z)] = {}
        empty[str(z)] = {}
        for key, signature, status in results:
            target = empty if status == "empty" else levels
            target[str(z)][key] = signature
            counts[status] += 1
        print(f"Zoom {z}: {len(levels[str(z)])} tiles", flush=True)

    native = defaultdict(list)
    for source in sources(public, imagery):
        left, top, right, bottom = source.bounds
        for x in range(math.floor(left / TILE_SIZE), math.ceil(right / TILE_SIZE)):
            for y in range(math.floor(top / TILE_SIZE), math.ceil(bottom / TILE_SIZE)):
                native[x, y].append(source)

    def render_native(job):
        (x, y), entries = job
        signature = digest([VERSION, MAX_ZOOM, x, y, [s.fingerprint for s in entries]])
        return save(MAX_ZOOM, x, y, signature, lambda: native_tile(x, y, entries))

    with ThreadPoolExecutor(max_workers=min(8, os.cpu_count() or 1)) as pool:
        collect(MAX_ZOOM, pool.map(render_native, sorted(native.items())))
        for z in range(MAX_ZOOM - 1, MIN_ZOOM - 1, -1):
            parents = defaultdict(list)
            for key, fingerprint in levels[str(z + 1)].items():
                x, y = map(int, key.split("/"))
                parents[x // 2, y // 2].append((x % 2, y % 2, fingerprint))

            def render_parent(job):
                (x, y), children = job
                children.sort()
                signature = digest([VERSION, z, x, y, children])
                return save(z, x, y, signature, lambda: parent_tile(directory, z, x, y, children))

            collect(z, pool.map(render_parent, sorted(parents.items())))

    index = {
        "tileSize": TILE_SIZE,
        "minZoom": MIN_ZOOM,
        "maxZoom": MAX_ZOOM,
        "levels": levels,
        "empty": empty,
    }
    temporary = index_path.with_suffix(".tmp")
    temporary.write_text(json.dumps(index, separators=(",", ":")))
    temporary.replace(index_path)
    # Remove tiles that no longer have imagery after a parcel update.
    for z, tiles in old.items():
        for key in tiles.keys() - levels.get(z, {}).keys():
            x, y = map(int, key.split("/"))
            tile_path(directory, int(z), x, y).unlink(missing_ok=True)
    image.cache_clear()
    print(f"{sum(map(len, levels.values()))} tiles; {counts['rendered']} generated, {counts['reused']} reused")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--local", action="store_true", help="include additional local parcel renders")
    args = parser.parse_args()
    build_tiles(local=args.local)
