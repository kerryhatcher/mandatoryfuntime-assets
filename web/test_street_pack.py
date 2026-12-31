import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from zipfile import ZipFile

from street_pack import unpack_scene


class StreetPackTest(unittest.TestCase):
    def test_instanced_street_furniture_and_partial_cache(self):
        with TemporaryDirectory() as tmp:
            archive = Path(tmp) / "intersection-123.zip"
            cache = Path(tmp) / "cache"
            members = [{"asset": a} for a in ("intersection-123", "lamp", "lamp")]
            with ZipFile(archive, "w") as pack:
                pack.writestr("123/scene.json", json.dumps({"members": members}))
                pack.writestr("123/manifest.json", "{}")
                pack.writestr("123/intersection-123.glb", b"road")
                pack.writestr("123/lamp.glb", b"lamp")
                pack.writestr("123/unrelated.glb", b"other")
            scene = unpack_scene(archive, "123", cache)
            self.assertEqual(json.loads(scene.read_text())["members"], members)
            self.assertFalse((cache / "unrelated.glb").exists())
            (cache / "lamp.glb").unlink()
            unpack_scene(archive, "123", cache)
            self.assertEqual((cache / "lamp.glb").read_bytes(), b"lamp")
