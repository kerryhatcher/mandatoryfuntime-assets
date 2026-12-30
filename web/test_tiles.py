import json
import math
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from PIL import Image

from tiles import build_tiles, pixel, TILE_SIZE, MIN_ZOOM, MAX_ZOOM, tile_path


def point(x, y):
    size = TILE_SIZE * 2**MAX_ZOOM
    return (
        math.degrees(math.atan(math.sinh(math.pi * (1 - 2 * y / size)))),
        x * 360 / size - 180,
    )


class TilePyramidTest(unittest.TestCase):
    def test_incremental_native_and_parent_tiles(self):
        with TemporaryDirectory() as directory:
            public = Path(directory)
            source = public / "satellite"
            source.mkdir()
            cx, cy = pixel(-83.638, 32.839, MAX_ZOOM)
            x, y = int(cx // TILE_SIZE), int(cy // TILE_SIZE)
            entries = {}
            for ident, offset, color in [("one", 0, "red"), ("two", 3, "blue")]:
                filename = source / f"{ident}.webp"
                Image.new("RGBA", (256, 256), color).save(filename, lossless=True)
                north, west = point((x + offset) * TILE_SIZE + 3, y * TILE_SIZE + 3)
                south, east = point((x + offset + 1) * TILE_SIZE - 3, (y + 1) * TILE_SIZE - 3)
                entries[ident] = {
                    "image": f"/satellite/{filename.name}",
                    "bounds": [[south, west], [north, east]],
                }
            (source / "index.json").write_text(json.dumps(entries))
            tile_dir = public / "satellite-tiles"
            manifest = tile_dir / "index.json"

            build_tiles(public)
            first = json.loads(manifest.read_text())
            self.assertEqual(set(first["levels"]), {str(z) for z in range(MIN_ZOOM, MAX_ZOOM + 1)})
            native = first["levels"][str(MAX_ZOOM)]
            one, two = f"{x}/{y}", f"{x + 3}/{y}"
            self.assertEqual(set(native), {one, two})
            with Image.open(tile_path(tile_dir, MAX_ZOOM, x, y)) as rendered:
                self.assertEqual(rendered.size, (256, 256))
                self.assertEqual(rendered.convert("RGBA").getpixel((128, 128)), (255, 0, 0, 255))
            unchanged_path = tile_path(tile_dir, MAX_ZOOM, x + 3, y)
            mtime = unchanged_path.stat().st_mtime_ns

            build_tiles(public)
            self.assertEqual(json.loads(manifest.read_text()), first)
            self.assertEqual(unchanged_path.stat().st_mtime_ns, mtime)

            Image.new("RGBA", (256, 256), "green").save(source / "one.webp", lossless=True)
            build_tiles(public)
            updated = json.loads(manifest.read_text())
            self.assertNotEqual(updated["levels"][str(MAX_ZOOM)][one], native[one])
            self.assertEqual(updated["levels"][str(MAX_ZOOM)][two], native[two])
            self.assertEqual(unchanged_path.stat().st_mtime_ns, mtime)
            for zoom in range(MIN_ZOOM, MAX_ZOOM):
                parent = f"{x >> (MAX_ZOOM - zoom)}/{y >> (MAX_ZOOM - zoom)}"
                self.assertNotEqual(updated["levels"][str(zoom)][parent], first["levels"][str(zoom)][parent])

            del entries["one"]
            (source / "index.json").write_text(json.dumps(entries))
            build_tiles(public)
            self.assertFalse(tile_path(tile_dir, MAX_ZOOM, x, y).exists())
            self.assertEqual(set(json.loads(manifest.read_text())["levels"][str(MAX_ZOOM)]), {two})


if __name__ == "__main__":
    unittest.main()
