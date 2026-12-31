"""Closed-solid acceptance and failure cases for exported building geometry."""

import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

import numpy as np
import trimesh as tm

from exteriors.solids import defects, exterior_files


def split_box():
    # Independent corners are common after the GLB exporter splits hard normals.
    vertices = tm.creation.box().triangles.reshape(-1, 3).copy()
    return tm.Trimesh(vertices, np.arange(len(vertices)).reshape(-1, 3), process=False)


class ExteriorSolidTests(unittest.TestCase):
    def assert_defect(self, mesh, reason):
        self.assertIn(reason, " ".join(defects(mesh)))

    def test_split_seams_survive_glb_round_trip(self):
        box = split_box()
        with TemporaryDirectory() as tmp:
            path = Path(tmp) / "exterior.glb"
            box.export(path)
            loaded = tm.load_scene(path, process=False).to_mesh()
            self.assertEqual(defects(loaded), [])

    def test_missing_triangle_and_missing_base(self):
        box = tm.creation.box()
        box.update_faces(np.arange(len(box.faces)) != 0)
        self.assert_defect(box, "3 open edges")
        box = tm.creation.box()
        box.update_faces(box.face_normals[:, 1] > -1)
        self.assert_defect(box, "4 open edges")

    def test_hairline_gap_is_not_welded(self):
        box = split_box()
        box.vertices[0, 0] += 1e-6
        self.assert_defect(box, "open edges")

    def test_through_hole_even_when_watertight(self):
        ring = tm.creation.torus(2, 0.5)
        self.assertTrue(ring.is_watertight)
        self.assert_defect(ring, "holes")

    def test_duplicate_face_and_degenerate_triangle(self):
        box = tm.creation.box()
        box.faces = np.vstack((box.faces, box.faces[0]))
        self.assert_defect(box, "3 non-manifold edges")
        box.faces = np.vstack((box.faces, [0, 0, 0]))
        self.assert_defect(box, "degenerate")

    def test_flipped_face_and_flat_shell(self):
        box = tm.creation.box()
        box.faces[0] = box.faces[0, ::-1]
        self.assert_defect(box, "inconsistently wound")
        flat = tm.Trimesh([[0, 0, 0], [1, 0, 0], [0, 1, 0]],
                          [[0, 1, 2], [2, 1, 0]], process=False)
        self.assert_defect(flat, "non-positive")

    def test_each_building_must_enclose_positive_volume(self):
        large = tm.creation.box(extents=[2, 2, 2])
        small = tm.creation.box().apply_translation([3, 0, 0])
        self.assertEqual(defects(large + small), [])
        small.invert()
        self.assertGreater((large + small).volume, 0)
        self.assert_defect(large + small, "non-positive")

    def test_shells_touching_at_one_vertex(self):
        box = tm.creation.box()
        self.assert_defect(box + box.copy().apply_translation([1, 1, 1]),
                           "non-manifold vertex")

    def test_empty_and_nonfinite(self):
        self.assert_defect(tm.Trimesh(), "empty")
        box = tm.creation.box()
        box.vertices[0, 0] = np.nan
        self.assert_defect(box, "non-finite")

    def test_asset_selection_keeps_missing_shells_and_excludes_props(self):
        with TemporaryDirectory() as tmp:
            pack = Path(tmp) / "site"
            pack.mkdir()
            nodes = [
                {"kind": "exterior", "id": "exterior", "asset": "exterior.glb"},
                {"kind": "library", "id": "library", "asset": "library.glb"},
                {"kind": "interior", "id": "inside", "parent": "library"},
                {"kind": "grounds", "id": "grounds", "asset": "grounds.glb"},
                {"kind": "object", "id": "bench", "asset": "bench.glb"},
            ]
            (pack / "parcel-index.json").write_text(json.dumps({"nodes": nodes}))
            self.assertEqual(exterior_files(pack, Path(tmp)),
                             [pack / "exterior.glb", pack / "library.glb"])

    def test_audit_exit_status_and_diagnostics(self):
        from contextlib import redirect_stdout
        from io import StringIO
        from unittest.mock import patch
        from exteriors import solids

        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            pack = root / "sources" / "example"
            pack.mkdir(parents=True)
            (pack / "manifest.json").write_text("{}")
            node = {"kind": "exterior", "id": "exterior", "asset": "exterior.glb"}
            (pack / "parcel-index.json").write_text(json.dumps({"nodes": [node]}))
            path = root / "game" / "example" / "exterior.glb"
            path.parent.mkdir(parents=True)
            args = ["--game", str(root / "game"), "example"]
            output = StringIO()
            with patch.object(solids, "PACKS", pack.parent), redirect_stdout(output):
                self.assertEqual(solids.main(args), 1)
                box = tm.creation.box()
                box.export(path)
                self.assertEqual(solids.main(args), 0)
                box.update_faces(np.arange(len(box.faces)) != 0)
                box.export(path)
                self.assertEqual(solids.main(args), 1)
            self.assertIn("missing export", output.getvalue())
            self.assertIn("example/exterior.glb 3 open edges", output.getvalue())
