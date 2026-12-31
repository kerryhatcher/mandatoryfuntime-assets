"""Offline inventory and package ownership invariants."""

import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import import_observations as importer

import observations as obs


class Observations(unittest.TestCase):
    def test_complete_inventory_has_no_duplicate_street_devices(self):
        result = importer.verify()
        self.assertEqual(result["records"], 4157)
        self.assertEqual(result["withheld"], 1012)
        self.assertEqual(len(result["kinds"]), 51)
        self.assertEqual(result["kinds"]["hvac"], 885)
        self.assertEqual(result["kinds"]["kerb"], 576)
        ids = set(importer.assignments())
        street = obs.ROOT / "tools/exteriors/rust/data/street-devices.txt"
        devices = {w[3:] for w in street.read_text().split() if w.startswith("id=")}
        self.assertTrue(ids.isdisjoint(devices))

    def test_closed_fences_are_lines_and_cabinets_can_be_polygons(self):
        corners = [[0, 0], [2, 0], [2, 1], [0, 0]]
        self.assertEqual(obs.shape_type("fence", corners), "LineString")
        self.assertEqual(obs.shape_type("cabinet", corners), "Polygon")
        self.assertEqual(obs.shape_type("fiber-loop", [[1, 2]]), "Point")
        with self.assertRaises(ValueError):
            obs.shape_type("cabinet", corners[:-1])
        with self.assertRaises(ValueError):
            obs.shape_type("kerb", [[1, 2]])

    def test_geojson_footprints_wind_counterclockwise_in_both_source_orders(self):
        from shapely.geometry import shape

        ring = [[0, 0], [3, 0], [3, 1], [0, 0]]
        for path in (ring, ring[::-1]):
            before = list(path)
            row = {"id": "box", "kind": "cabinet", "xz": path}
            polygon = shape(obs.feature("owner", row)["geometry"])
            self.assertTrue(polygon.exterior.is_ccw)
            self.assertEqual(path, before)
        row["xz"] = [[0, 0], [1, 1], [2, 2], [0, 0]]
        with self.assertRaisesRegex(ValueError, "Invalid footprint"):
            obs.feature("owner", row)

    def test_mixed_and_unknown_sources_keep_only_public_references(self):
        line = (
            "hvac 4.0 6.0 wide=2.0 on=roof from=source "
            "known=seen date=2026 basis=county-aerial,web-photo id=mb-0123456789"
        )
        row = importer.parse(line, "a" * 40, 2)
        for basis in [row["basis"], ["drawing"], ["unknown"]]:
            ref = obs.public_record(row | {"basis": basis})
            self.assertTrue(ref["withheld"])
            self.assertEqual(ref["basis"], basis)
            self.assertFalse({"xz", "wide", "on"} & ref.keys())
            self.assertIsNone(obs.feature("example", ref)["geometry"])
        self.assertIsNotNone(obs.feature("example", row)["geometry"])

    def test_unsafe_source_details_are_rejected_before_export(self):
        from tempfile import TemporaryDirectory

        with TemporaryDirectory() as tmp:
            relative = Path("parcels/us/ga/bibb/Q073-0648")
            folder = Path(tmp) / relative
            folder.mkdir(parents=True)
            data = json.loads((obs.ROOT / relative / obs.SOURCE).read_bytes())
            row = next(r for r in data["records"] if r.get("withheld"))
            row["xz"] = [[4, 6]]
            (folder / obs.SOURCE).write_text(json.dumps(data))
            with self.assertRaisesRegex(ValueError, "Non-public"):
                obs.layer(folder)

    def test_coordinates_and_label_separation(self):
        line = (
            "park-sign 3.1 -3.1 words=Protected_text from=protected-note "
            "known=seen date=2026 basis=own-photo id=mb-0123456789"
        )
        row = importer.parse(line, "a" * 40, 25)
        self.assertTrue(row["has_label"])
        self.assertNotIn("protected", obs.compact(row).lower())
        point = obs.feature("example", row)["geometry"]
        self.assertEqual(point["coordinates"], (-83.62823370, 32.83779450))
        with self.assertRaises(ValueError):
            importer.parse(line + " known=guess", "b" * 40, 1)

    def test_each_owner_resolves_and_every_node_is_local(self):
        net = json.loads((obs.ROOT / "roads" / obs.SCOPE / "network.json").read_bytes())
        for folder in obs.packages():
            family = folder.parents[3].name
            if family == "parcels":
                index = json.loads((folder / "parcel-index.json").read_bytes())
                nodes = {n["id"] for n in index["nodes"]}
                self.assertEqual(index["parcel"]["id"], obs.owner_id(folder))
            else:
                nodes = set()
                if family in {"roads", "intersections"}:
                    module = family[:-1] + "-" + folder.name
                    if not (folder / "manifest.json").exists():
                        self.assertIn(module, net["assets"])
            records = obs.read(folder)
            self.assertTrue(all("words" not in r and "from" not in r for r in records))
            links = [r["node"] for r in records if "node" in r]
            self.assertEqual(len(links), len(set(links)), folder)
            obs.layer(folder, nodes)

    def test_rendering_requires_a_supported_reviewed_point(self):
        row = {
            "kind": "hvac",
            "xz": [[1, 2]],
            "on": "roof",
            "known": "seen",
            "id": "a",
            "node": "a",
        }
        obs.validate_equipment(row)
        for change in [
            {"node": "b"},
            {"kind": "wall"},
            {"on": "wall"},
            {"known": "guess"},
            {"xz": [[1, 2], [3, 4]]},
            {"kind": "yard-light", "on": "ground", "heads": 2},
        ]:
            with self.subTest(change=change), self.assertRaises(ValueError):
                obs.validate_equipment(row | change)

    def test_gameplay_export_keeps_survey_anchors_and_empty_selections(self):
        from tempfile import TemporaryDirectory
        from unittest.mock import patch

        import numpy as np
        from exteriors import export

        pack = export.PACKS / "P082-0050"
        example = export.PACKS / "P074-0577"
        meta = json.loads((pack / "manifest.json").read_bytes())
        other = json.loads((example / "manifest.json").read_bytes())
        with TemporaryDirectory() as tmp:
            raw = Path(tmp)
            with patch.object(export.subprocess, "run"):
                export.render([pack, example], raw)
            equipment = json.loads((raw / "equipment.json").read_bytes())
            self.assertEqual(equipment[other["module"]], [])
            rows = equipment[meta["module"]]
            self.assertEqual(len(rows), 4)
            models = {r["id"]: "utilities/hvac/package" for r in rows}
            recipe = {"walls": [[1, 2, 3]]}
            info = dict(meta, shared_models=models, gameplay=recipe)
            triangle = (
                np.array([[0, 0, 0], [1, 0, 0], [0, 0, 1]], dtype="f4"),
                np.tile([0.0, 1.0, 0.0], (3, 1)),
                np.full((3, 4), 255, dtype="u1"),
                np.array([[0, 1, 2]]),
            )
            groups = {key: [triangle] for key in models}
            with patch.object(export, "read", return_value=(info, groups)):
                index, _, gameplay = export.generate(pack, raw)
            self.assertEqual(gameplay, recipe)
            ox, oz = meta["origin_game_xz"]
            for row, node in zip(rows, index["nodes"][1:], strict=True):
                x, _, z = node["xyz_m"]
                self.assertEqual(row["id"], node["id"])
                np.testing.assert_allclose([x + ox, z + oz], row["xz"][0], atol=0.001)

    def test_survey_placements_use_the_observed_anchor_once(self):
        from collections import Counter

        models = {
            "hvac": "utilities/hvac/package",
            "vent": "utilities/hvac/vent",
            "cabinet": "utilities/boxes/field",
            "yard-light": "lighting/posts/site",
        }
        counts = Counter()
        for folder in obs.packages():
            if folder.parents[3].name != "parcels":
                continue
            index = json.loads((folder / "parcel-index.json").read_bytes())
            nodes = {n["id"]: n for n in index["nodes"] if n["id"].startswith("mb-")}
            for row in obs.read(folder):
                if row["representation"] != "generate":
                    continue
                node = nodes.pop(row["id"])
                self.assertEqual(node["model"], models[row["kind"]])
                self.assertEqual(node["asset"], row["id"] + ".glb")
                x, _, z = node["xyz_m"]
                ox, oz = index["parcel"]["origin_game_xz"]
                self.assertAlmostEqual(x + ox, row["xz"][0][0], delta=0.001)
                self.assertAlmostEqual(z + oz, row["xz"][0][1], delta=0.001)
                counts[row["kind"]] += 1
            self.assertFalse(nodes, folder)
        self.assertEqual(
            counts, {"hvac": 19, "vent": 14, "cabinet": 2, "yard-light": 1}
        )

    def test_literal_paths_are_contiguous_and_specific_to_one_recipe(self):
        from tempfile import TemporaryDirectory

        row = {"id": "a", "xz": [[1, 2], [3, 4]], "representation": "nearby"}
        with TemporaryDirectory() as tmp:
            folder = Path(tmp)
            source = folder / "geometry" / "mod.rs"
            source.parent.mkdir()
            source.write_text(
                "// [[1, 2], [3, 4]]\nlet a = [1., 2.]; let b = [3., 4.];"
            )
            self.assertEqual(importer.recipe_matches(folder, [row]), {})
            source.write_text("let line = [[3., 4.], [1., 2.]];")
            self.assertEqual(
                importer.recipe_matches(folder, [row]), {"a": "geometry/mod.rs"}
            )
            (source.parent / "other.rs").write_text(source.read_text())
            self.assertEqual(importer.recipe_matches(folder, [row]), {})

    def test_existing_placements_cannot_move_or_be_claimed_twice(self):
        folder = obs.ROOT / "parcels" / obs.SCOPE / "Q073-0648"
        row = next(
            r
            for r in obs.read(folder)
            if r["representation"] == "existing" and "xz" in r
        )
        with self.assertRaisesRegex(ValueError, "moved placement"):
            importer.check_placements(folder, [row | {"xz": [[0, 0]]}])
        with self.assertRaisesRegex(ValueError, "repeated node"):
            importer.check_placements(folder, [row, row])

    def test_refresh_keeps_old_decisions_but_only_builds_current_revision(self):
        from tempfile import TemporaryDirectory

        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            relative = Path("places/us/ga/bibb/outlying-west")
            folder = root / relative
            folder.mkdir(parents=True)
            doc = json.loads((obs.ROOT / relative / obs.SOURCE).read_bytes())
            doc["revision"] = "a" * 40
            (folder / obs.SOURCE).write_text(json.dumps(doc))
            (root / obs.INDEX).parent.mkdir()
            (root / obs.INDEX).write_text(json.dumps({"revision": doc["revision"]}))
            with self.assertRaisesRegex(ValueError, "Wrong observation header"):
                obs.read(folder)
            ids = [r["id"] for r in doc["records"]]
            decisions = importer.refresh_decisions({}, root)
            self.assertEqual(set(decisions), set(ids))
            self.assertNotIn(ids[0], importer.refresh_decisions({ids[0]: None}, root))
            with self.assertRaisesRegex(ValueError, "Review changed IDs"):
                importer.stage({}, decisions, root / "stage")

    def test_archive_layers_survive_without_the_source_checkout(self):
        from tempfile import TemporaryDirectory
        from zipfile import ZipFile

        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive = root / "observations.zip"
            # Use two small packages so the test never writes to target/game.
            folders = ["places/us/ga/bibb/outlying-west", "roads/us/ga/bibb/81084174"]
            for name in folders:
                source = obs.ROOT / name / obs.SOURCE
                folder = root / name
                folder.mkdir(parents=True)
                (folder / obs.SOURCE).write_bytes(source.read_bytes())
            (root / obs.INDEX).parent.mkdir()
            (root / obs.INDEX).write_text(json.dumps(obs.inventory(root)))
            (root / "LICENSE").write_text("test")
            obs.export_all(root)
            obs.export_all(root, archive)
            with ZipFile(archive) as bundle:
                for name in folders:
                    owner = obs.owner_id(root / name)
                    data = bundle.read(f"{owner}/{obs.LAYER}")
                    features = json.loads(data)["features"]
                    self.assertTrue(features)
                    self.assertTrue(
                        all(f["properties"]["owner"] == owner for f in features)
                    )
            dest = root / "target/gis/places/outlying-west"
            (dest / obs.LAYER).write_bytes(b"stale")
            with self.assertRaisesRegex(ValueError, "stale observations"):
                obs.check_layer(root / folders[0], dest)
            (root / folders[0] / obs.SOURCE).unlink()
            obs.write_layer(root / folders[0], dest)
            self.assertFalse((dest / obs.LAYER).exists())
