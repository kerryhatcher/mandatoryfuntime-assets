"""Package regressions for the December field corrections."""
import json
import unittest
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def index(parcel):
    return json.loads((ROOT / "parcels/us/ga/bibb" / parcel / "parcel-index.json").read_bytes())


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
