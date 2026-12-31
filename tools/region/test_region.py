import json
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

import inventory as inv
import numpy as np
import pack
import regional
import shapely as sh
import verify


class RegionTests(unittest.TestCase):
    def test_source_comparison_uses_rust_f32_precision(self):
        shape = [[-9909.7998046875, -1538.0999755859375]]
        self.assertTrue(inv.same_points([(-9909.8, -1538.1)], shape))
        self.assertFalse(inv.same_points([(-9909.7, -1538.1)], shape))

    def test_reviewed_shape_edits_preserve_ids_and_reject_conflicts(self):
        from hashlib import sha256

        before = "area lot 0 0 1 0 1 1"
        after = "area lot 0 0 1 0 2 2"
        original = inv.feature_id(before, 0)
        rule = dict(
            id=original,
            sha256=sha256(after.encode()).hexdigest(),
            reason="Correct surveyed corner",
        )
        changes = inv.read_overrides("landcover", [rule])
        self.assertEqual(inv.feature_id(after, 0, changes), original)
        self.assertNotEqual(inv.feature_id(after + " ", 0, changes), original)
        for rules in [
            [rule, rule],
            [dict(rule, reason="")],
            [dict(rule, id=inv.feature_id(after, 0))],
        ]:
            with self.assertRaises(ValueError):
                inv.read_overrides("landcover", rules)
        rows = list(inv.changes({"a": 1, "b": 2, "c": 3}, {"a": 1, "b": 3, "d": 4}))
        self.assertEqual([r["id"] for r in rows], ["b", "c", "d"])

    def test_signed_edges(self):
        self.assertEqual(inv.owner((-1001, -3, -999, 3)), (-1, 0))
        self.assertEqual(inv.owner((-1002, -4, -999, 3)), (-2, -1))

    def test_ids_survive_insertion_and_keep_duplicates_distinct(self):
        rows = ["area lot 0 0 1 0 1 1", "area grass 0 0 1 0 1 1"]
        ids = lambda xs: [inv.feature_id(s, xs[:i].count(s)) for i, s in enumerate(xs)]
        self.assertEqual(ids(rows)[1], ids(rows[1:])[0])
        self.assertEqual(len(set(ids(rows * 2))), 4)


class PackageTests(unittest.TestCase):
    def test_checked_in_ownership_and_all_tiles(self):
        tiles = regional.catalog()
        self.assertEqual(len(tiles), 778)
        self.assertEqual(
            sum(t["active"] for k, t in tiles.items() if k.startswith("buildings-")),
            49312,
        )
        self.assertEqual(len(regional.select(tiles, None, [], False)), 8)
        self.assertEqual(len(regional.select(tiles, "landcover", [], True)), 484)
        for key in ("../buildings", "buildings-x-1-z00", "--all", "landcover-x99-z0"):
            with self.assertRaises(ValueError):
                regional.select(tiles, None, [key], False)
        name = "buildings-x-1-z0"
        records = regional.load(name, tiles[name])
        self.assertNotIn("building-0b96e03b3fa81156", records)
        self.assertNotIn("building-d1fbef9f327f6637", records)
        self.assertNotIn("building-6a76596deadbced1", records)
        with self.assertRaises(ValueError):
            regional.load(name, dict(tiles[name], sha256="old"))

    def test_web_outlines_include_spills_and_source_ground(self):
        import map_layers

        shape = sh.box(-20, -20, 30, 40)
        r = {"src": ["map.txt", 2], "kind": "water"}
        bounds, data = map_layers.vectors({"cover-id": (r, shape)})
        feature = data["features"][0]
        self.assertEqual(feature["id"], "cover-id")
        self.assertTrue(np.isfinite(feature["properties"]["source_y"]))
        self.assertEqual(bounds, list(sh.geometry.shape(feature["geometry"]).bounds))
        self.assertTrue(sh.box(*bounds).covers(sh.Point(inv.GAME_TO_WGS @ (29, 39))))

    def test_real_edges_compare_at_fine_breakpoints_and_leave_cuts_open(self):
        import seams

        coarse = np.array([[[0.0, 0.0], [5.0, 5.0]]])
        fine = np.array([[[0.0, 0.0], [1.0, 1.0]], [[1.0, 1.0], [5.0, 5.0]]])
        seams.compare(coarse, fine, "match")
        fine[0, 1, 1] += 0.008
        with self.assertRaisesRegex(ValueError, "Height mismatch"):
            seams.compare(coarse, fine, "broken")
        vertices = np.array(
            [[0, 0, 0], [0, 0, 1], [1, 0, 0], [0, 0, 4], [0, 0, 5], [1, 0, 5]]
        )
        segments = seams.segments(vertices, np.array([[0, 1, 2], [3, 4, 5]]), 0, 0)
        np.testing.assert_array_equal(segments[:, :, 0], [[0, 1], [4, 5]])

    def test_empty_edges_and_holes(self):
        tasks = list(regional.requests("landcover-x-11-z10", {}))
        self.assertEqual([q["tile"] for q in tasks], [[-41, 40]])
        outer = sh.box(0, 0, 5, 5)
        inner = sh.box(1, 1, 3, 3)
        features = {
            "a": ({"kind": "park"}, inner),
            "b": ({"kind": "wood"}, outer),
            "c": ({"kind": "water"}, outer),
        }
        req = next(regional.requests("landcover-x0-z0", features))
        by_id = {
            key: sum(sh.Polygon(p).area for p in rings)
            for key, _, rings in req["areas"]
        }
        self.assertEqual(by_id, dict(a=4, b=21, c=25))

    def test_mesh_placement_and_standalone_files(self):
        key = "building-1234567890123456"
        name = "buildings-x-1-z0"
        pos = np.array(
            [[-98.0, 3.0, 0.0], [-98.0, 3.0, 2.0], [-96.0, 3.0, 2.0]], dtype="<f4"
        )
        parts = [
            (
                pos,
                np.tile(np.array([0, 1, 0], dtype="<f4"), (3, 1)),
                np.full((3, 4), 255, "u1"),
                np.array([[0, 1, 2], [0, 0, 0]], "<u4"),
            )
        ]
        with TemporaryDirectory() as temp, patch.object(pack, "OUT", Path(temp)):
            tile = Path(temp) / "buildings" / name
            tile.mkdir(parents=True)
            item = pack.place(tile, key, parts)
            self.assertEqual(item["triangles"], 1)
            pack.finish(
                tile,
                name,
                {"sha256": "fixture"},
                {key: ({"kind": "flat"}, sh.box(-98, 0, -96, 2))},
                [item],
            )
            dest = pack.single(name, key)
            data = (dest / (key + ".glb")).read_bytes()
            self.assertEqual(data, (tile / (key + ".glb")).read_bytes())
            mesh = verify.arrays(data)
            np.testing.assert_allclose(mesh[0] + item["xyz"], pos)
            self.assertEqual(
                json.loads((dest / "placement.json").read_bytes())[key],
                pack.matrix(0, 0),
            )
            with self.assertRaises(ValueError):
                verify.arrays(data[:-4])
            first = pack.archive(dest, Path(temp) / "a.zip")
            second = pack.archive(dest, Path(temp) / "b.zip")
            self.assertEqual(first["sha256"], second["sha256"])

    def test_exporting_a_raised_part_includes_its_support_and_siblings(self):
        name = "buildings-x0-z0"
        with TemporaryDirectory() as temp, patch.object(pack, "OUT", Path(temp)):
            tile = Path(temp) / "buildings" / name
            tile.mkdir(parents=True)
            features = []
            items = []
            for key in ("shell", "tower", "sibling", "unrelated"):
                props = {"parent": "shell"} if key in ("tower", "sibling") else {}
                features.append({"id": key, "properties": props})
                items.append({"node": key, "xyz": [len(items), 0, 10]})
                (tile / (key + ".glb")).write_bytes(key.encode())
            pack.save(tile / "features.json", items)
            pack.save(tile / "footprints.geojson", {"features": features})
            for key in ("tower", "shell"):
                dest = pack.single(name, key)
                self.assertEqual(
                    {f.stem for f in dest.glob("*.glb")}, {"shell", "tower", "sibling"}
                )
                self.assertEqual(
                    json.loads((dest / "placement.json").read_bytes())[key],
                    pack.matrix(0, 0),
                )

    def test_site_mask_keeps_slope_and_uncovered_ground(self):
        import review

        xyz = np.array([[0, 0, 0], [0, 2, 2], [2, 2, 0], [2, 4, 2]], dtype="<f4")
        src = (
            xyz,
            np.tile(np.array([0, 1, 0], dtype="<f4"), (4, 1)),
            np.full((4, 4), 255, "u1"),
            np.array([[0, 1, 2], [2, 1, 3]], "<u4"),
        )
        result = review.clip(src, sh.box(0.25, 0.25, 1.25, 1.25))
        points, _, _, faces = result
        np.testing.assert_allclose(points[:, 1], points[:, 0] + points[:, 2])
        area = sh.area(sh.polygons(points[faces][:, :, [0, 2]])).sum()
        self.assertAlmostEqual(area, 3)
        self.assertEqual(len(review.clip(src, sh.box(-1, -1, 3, 3))[3]), 0)
        self.assertEqual(len(src[3]), 2)
