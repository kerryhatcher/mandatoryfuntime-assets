import json
import re
import unittest

import export
from import_poplar import zones


class PoplarTests(unittest.TestCase):
    def setUp(self):
        self.route = json.loads(export.ROUTE.read_text())
        self.sources = export.packs(self.route)

    def test_library_to_fifth_includes_both_carriageways(self):
        export.validate(self.route, self.sources)
        self.assertEqual((self.route["start"], self.route["end"]), (13218318, 13219001))
        self.assertEqual(len(self.route["edges"]), 30)
        self.assertEqual(len(self.route["nodes"]), 30)
        self.assertEqual(set(self.sources), set(dict(zones())))
        for key, (_, meta) in self.sources.items():
            if meta["kind"] == "road":
                for way in meta["osm_way_ids"]:
                    osm = self.route["osm_ways"][str(way)]
                    self.assertEqual(
                        len(osm["node_ids"]), len(osm["centerline_game_xz"])
                    )
                    self.assertIn("highway", osm["tags"])

    def test_missing_median_link_is_rejected(self):
        self.route["edges"].remove(81082116)
        with self.assertRaisesRegex(ValueError, "incident edges"):
            export.validate(self.route, self.sources)

    def test_misaligned_edge_is_rejected(self):
        self.sources[81061810][1]["centerline_game_xz"][0][0] += 1
        with self.assertRaisesRegex(ValueError, "Broken geometry"):
            export.validate(self.route, self.sources)

    def test_no_duplicate_sidewalk_rows_or_dangling_overhead_lines(self):
        posts = set()
        endpoints = set()
        rows = set()
        for path, _ in self.sources.values():
            source = (path / "geometry/mod.rs").read_text()
            for a, b in re.findall(r"draw_section\(s, (\d+), (\d+)\)", source):
                run = set(range(int(a), int(b)))
                self.assertTrue(rows.isdisjoint(run))
                rows.update(run)
            for line in re.findall(r's.device\("([^"]+)"\)', source):
                kind, x, z, *rest = line.split()
                if kind in ("pole", "mast", "light"):
                    posts.add((float(x), float(z)))
                if kind in ("wire", "span", "arm"):
                    endpoints.add((float(x), float(z)))
                if kind in ("wire", "span"):
                    endpoints.add(tuple(map(float, rest[:2])))
        self.assertTrue(rows and endpoints)
        self.assertEqual(endpoints - posts, set())
