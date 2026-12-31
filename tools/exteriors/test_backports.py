"""Package regressions for the December field corrections."""

import json
import unittest
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def index(parcel):
    file = ROOT / "parcels/us/ga/bibb" / parcel / "parcel-index.json"
    return json.loads(file.read_bytes())


class FieldCorrections(unittest.TestCase):
    def test_tattnall_equipment_is_packaged_locally(self):
        park = index("site-tattnall-square-park")
        expected = {
            "furniture/playground/swings": 2,
            "furniture/playground/two-deck": 1,
            "furniture/racks/panel": 1,
            "furniture/fountains/bottle-filler": 1,
        }
        objects = [n for n in park["nodes"] if n.get("model") in expected]
        self.assertEqual(Counter(n["model"] for n in objects), expected)
        self.assertTrue(expected.keys() <= park["shared_models"].keys())
        self.assertEqual(len(set(n["asset"] for n in objects)), len(objects))
        for node in objects:
            self.assertEqual(node["asset"], node["id"] + ".glb")

    def test_park_water_stays_with_its_fountain(self):
        park = index("Q073-0648")
        nodes = {node["id"]: node for node in park["nodes"]}
        for key in ("college-wall", "red-wall", "long-stairs", "landing-seats"):
            self.assertEqual(nodes[key]["asset"], key + ".glb")
        for key in (
            "fountain",
            "fountain-02",
            "fountain-03",
            "fountain-04",
            "fountain-05",
            "fountain-pool",
        ):
            with self.subTest(fountain=key):
                water = nodes[key + ".water"]
                self.assertEqual(water["kind"], "water")
                self.assertEqual(water["parent"], key)
                self.assertEqual(water["asset"], nodes[key]["asset"])

    def test_public_overrides_are_independently_replaceable(self):
        expected = {
            "Q073-0617": "signage",
            "Q074-0475": "signage",
            "site-five-star-stadium": "artwork",
            "site-highland-hills-grounds": "signage",
            "Q074-0436": "signage",
            "site-rehabilitation-hospital": "signage",
            "Q074-0418": "signage",
            "site-city-auditorium": "artwork",
        }
        for parcel, layer in expected.items():
            with self.subTest(parcel=parcel):
                nodes = {n["id"]: n for n in index(parcel)["nodes"]}
                self.assertEqual(nodes[layer]["kind"], layer)
                self.assertEqual(nodes[layer]["xyz_m"], [0, 0, 0])
                self.assertEqual(nodes[layer]["asset"], layer + ".glb")

    def test_each_exterior_includes_its_own_models_and_terrain(self):
        catalog = json.loads((ROOT / "shared/catalog.json").read_bytes())
        for manifest in (ROOT / "parcels/us/ga/bibb").glob("*/manifest.json"):
            parcel = json.loads(manifest.read_bytes())
            if "module" not in parcel:
                continue  # The intersection uses the separate civic exporter.
            with self.subTest(parcel=parcel["id"]):
                package = index(manifest.parent.name)
                self.assertEqual(package["parcel"], parcel)
                nodes = package["nodes"]
                ids = {n["id"] for n in nodes}
                self.assertEqual(len(ids), len(nodes))
                self.assertTrue({"terrain", "scene"} <= ids)
                models = {}
                for node in nodes:
                    if node["id"] == "scene":
                        continue
                    self.assertEqual(node["parent"], "scene")
                    self.assertEqual(node["asset"], node["id"] + ".glb")
                    if "model" in node:
                        models[node["model"]] = catalog[node["model"]]
                self.assertEqual(package.get("shared_models", {}), models)
