"""Exercise release caching with tiny in-memory geometry and isolated outputs."""

import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import numpy as np
from PIL import Image


@unittest.skipUnless((Path(__file__).parent / "release/catalog.json").is_file(),
                     "requires a staged registry")
class PreviewCacheTests(unittest.TestCase):
    def test_nested_dependencies_and_missing_files(self):
        import thumbs

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "web"
            release, out, satellite = root / "release", root / "thumbs", root / "maps"
            for directory in (release, out, satellite):
                directory.mkdir(parents=True)
            (release / "mesh.glb").write_bytes(b"mesh")
            (release / "other.glb").write_bytes(b"other")
            (release / "site-scene.json").write_text(json.dumps({"parcel": "site"}))

            def asset(name, dependency=None):
                deps = [{"parcel": "site", "asset": dependency}] if dependency else []
                return {"url": name, "sha256": name, "dependencies": deps}

            assets = {"scene": asset("site-scene.json", "mesh"),
                      "mesh": asset("mesh.glb", "texture"),
                      "texture": asset("texture.png")}
            sites = {"site": {"id": "site", "file_prefix": "site-", "assets": assets}}
            vertices = np.eye(3)
            with (
                patch.multiple(thumbs, root=root, out=out, satellite_dir=satellite,
                               release=release, sites=sites),
                patch.object(thumbs, "scene_geometry",
                             return_value=(vertices, vertices, vertices)) as geometry,
                patch.object(thumbs, "map_preview", return_value={}),
                patch.object(thumbs, "release_map_previews"),
                patch.object(thumbs, "render", return_value=Image.new("RGBA", (4, 4))),
            ):
                def renders():
                    geometry.reset_mock()
                    thumbs.release_previews()
                    return {call.args[0].name for call in geometry.call_args_list}

                self.assertEqual(renders(), {"mesh.glb", "other.glb", "site-scene.json"})
                self.assertEqual(renders(), set())
                (out / "other.webp").unlink()
                self.assertEqual(renders(), {"other.glb"})
                assets["texture"]["sha256"] = "new"
                self.assertEqual(renders(), {"mesh.glb", "site-scene.json"})
                before = thumbs.scene_fingerprint(sites["site"])
                boundary = root.parent / "parcels/site/site-boundary.geojson"
                boundary.parent.mkdir(parents=True)
                boundary.write_text("{}")
                self.assertNotEqual(before, thumbs.scene_fingerprint(sites["site"]))
