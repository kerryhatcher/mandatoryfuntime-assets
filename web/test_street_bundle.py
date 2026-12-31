from hashlib import sha256
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from zipfile import ZipFile

from release import expand_streets


class StreetBundleTest(unittest.TestCase):
    def setUp(self):
        folder = TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.index = self.root / "roads-network.json"
        self.transport = self.root / "street-tiles.zip"
        self.name = "streets-x-1-z0.zip"
        self.tile = b"street tile"

    def prepare(self, name, data):
        with ZipFile(self.transport, "w") as archive:
            archive.writestr(name, data)
        entry = dict(file=name, bytes=len(self.tile), sha256=sha256(self.tile).hexdigest())
        self.index.write_text(json.dumps({"tiles": [entry]}))

    def test_restores_indexed_tile(self):
        self.prepare(self.name, self.tile)
        files = expand_streets(self.transport, self.index, self.root)
        self.assertEqual(files, {self.name: sha256(self.tile).hexdigest()})
        self.assertEqual((self.root / self.name).read_bytes(), self.tile)

    def test_rejects_missing_or_modified_tile_and_invalid_name(self):
        self.prepare(self.name, b"street fake")
        with self.assertRaisesRegex(ValueError, "contents"):
            expand_streets(self.transport, self.index, self.root)
        self.index.write_text('{"tiles":[]}')
        with self.assertRaisesRegex(ValueError, "tile index"):
            expand_streets(self.transport, self.index, self.root)
        self.prepare("../" + self.name, self.tile)
        with self.assertRaisesRegex(ValueError, "name"):
            expand_streets(self.transport, self.index, self.root)
