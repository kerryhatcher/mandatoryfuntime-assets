import json
from io import BytesIO
from PIL import Image
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from zipfile import ZipFile

from cdn_map_bundle import BUNDLE, expand, expand_parts, package, publish_index, valid_map_key


class MapBundleTest(unittest.TestCase):
    def test_standard_xyz_paths_and_rebase(self):
        prefix = "satellite"
        tile = prefix + "/23/123456/654321.png"
        descriptor = prefix + "/tilejson.json"
        data = {
            "tilejson": "3.0.0", "version": "f" * 20, "scheme": "xyz",
            "tileSize": 256, "format": "png", "minzoom": 23, "maxzoom": 23,
            "coverage": {"23": {"123456": [[654321, 654321]]}}, "tile_count": 1,
        }
        base = "https://cdn.mandatoryfun.org/v0.1.1/"
        published = publish_index(data, base, prefix)
        self.assertEqual(published, publish_index(json.loads(published), base, prefix))
        self.assertTrue(valid_map_key(tile))
        self.assertTrue(valid_map_key("regions/index.json"))
        self.assertTrue(valid_map_key("regions/buildings-x-10-z0.json"))
        self.assertTrue(valid_map_key("regions/landcover-x0-z-2.json"))
        self.assertFalse(valid_map_key("regions/../index.json"))
        self.assertTrue(valid_map_key("map/streets/us/ga/bibb/roads/81061810.geojson"))
        self.assertTrue(valid_map_key("map/streets/us/ga/bibb/intersections/13218318.geojson"))
        self.assertFalse(valid_map_key(prefix + "/23/99999999/0.png"))
        self.assertFalse(valid_map_key(prefix + "/../../outside.png"))

        with TemporaryDirectory() as directory:
            root = Path(directory)
            archive = root / BUNDLE
            buffer = BytesIO()
            Image.new("RGBA", (256, 256), "red").save(buffer, format="PNG")
            png = buffer.getvalue()
            with ZipFile(archive, "w") as bundle:
                bundle.writestr(tile, png)
                bundle.writestr(descriptor, published)
            destination = root / "cdn"
            files = expand(archive, destination, base)
            self.assertEqual(set(files), {tile, descriptor})
            self.assertEqual((destination / tile).read_bytes(), png)
            self.assertEqual((destination / descriptor).read_bytes(), published)
            self.assertEqual(list(package(archive)), [BUNDLE])
            parts = list(package(archive, limit=200))
            self.assertGreater(len(parts), 1)
            self.assertFalse(archive.exists())
            self.assertEqual(expand_parts(root, parts[::-1], root / "restored", base), files)
            for invalid in (parts[1:], [BUNDLE, *parts]):
                with self.assertRaises(ValueError):
                    expand_parts(root, invalid, destination, base)

            with ZipFile(archive, "w") as bundle:
                bundle.writestr(descriptor, published)
            with self.assertRaises(ValueError):
                expand(archive, destination, base)


if __name__ == "__main__":
    unittest.main()
