import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

import numpy as np

import appearance
import export


class AppearanceTests(unittest.TestCase):
    def test_replacement_extent_cannot_move_the_artwork(self):
        meta = {"id": "us/ga/bibb/demo", "origin_game_xz": [40, 55]}
        for width in [1, 12]:
            triangle = (
                np.array([[43, 7, 52], [43 + width, 7, 52], [43, 9, 52]], dtype=float),
                np.tile([0.0, 0.0, 1.0], (3, 1)),
                np.full((3, 4), 255, dtype="u1"),
                np.array([[0, 1, 2]]),
            )
            for layer in export.APPEARANCE:
                index, meshes = export.assemble(meta, {layer: [triangle]}, {})
                self.assertEqual(index["nodes"][1]["xyz_m"], [0, 0, 0])
                self.assertEqual(meshes[layer].vertices[0].tolist(), [3, 7, -3])

    def test_catalog_is_limited_to_selected_files_and_matching_identity(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            parcel = "us/ga/bibb/demo"
            folder = root / parcel
            folder.mkdir(parents=True)
            meta = dict(id=parcel, name="Example", address="1 Hill St", version="1")
            index = dict(parcel=meta, bounds=[0, 0, 1, 1], nodes=[])
            (folder / "parcel-index.json").write_text(json.dumps(index))
            names = export.display_names(meta)
            path = folder / "names.json"
            path.write_text(json.dumps(names))
            url = "https://example.org/file?signature=example"
            urls = {f"{parcel}/names.json": url}
            result = appearance.catalog(root, urls, root)
            assets = result["parcels"][parcel]["assets"]
            self.assertEqual(set(assets), {"names"})
            self.assertEqual(assets["names"]["bytes"], path.stat().st_size)
            self.assertEqual(assets["names"]["url"], url)
            for key in ["../names.json", f"{parcel}/exterior.glb"]:
                with self.assertRaises(ValueError):
                    appearance.catalog(root, {key: url}, root)
            path.write_text(json.dumps(dict(names, parcel="another")))
            with self.assertRaises(ValueError):
                appearance.catalog(root, urls, root)
