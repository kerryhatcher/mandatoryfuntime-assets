"""Offline inventory and package ownership invariants."""

import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import observations as obs
import import_observations as importer


class Observations(unittest.TestCase):
    def test_complete_inventory_has_no_duplicate_street_devices(self):
        result = importer.verify()
        self.assertEqual(result["records"], 4157)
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
        row = dict(kind="hvac", xz=[[1, 2]], on="roof", known="seen", id="a", node="a")
        obs.validate_equipment(row)
        for change in [
            dict(node="b"), dict(kind="wall"), dict(on="wall"), dict(known="guess"),
            dict(xz=[[1, 2], [3, 4]]), dict(kind="yard-light", on="ground", heads=2),
        ]:
            with self.subTest(change=change), self.assertRaises(ValueError):
                obs.validate_equipment(row | change)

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
        self.assertEqual(counts, {"hvac": 19, "vent": 14, "cabinet": 2, "yard-light": 1})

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
                    self.assertTrue(all(f["properties"]["owner"] == owner for f in features))
            dest = root / "target/gis/places/outlying-west"
            (dest / obs.LAYER).write_bytes(b"stale")
            with self.assertRaisesRegex(ValueError, "stale observations"):
                obs.check_layer(root / folders[0], dest)
            (root / folders[0] / obs.SOURCE).unlink()
            obs.write_layer(root / folders[0], dest)
            self.assertFalse((dest / obs.LAYER).exists())
