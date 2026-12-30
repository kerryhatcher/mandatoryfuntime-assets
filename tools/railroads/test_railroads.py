import json
import math
import unittest
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile

import export
import import_terminal as source


class TerminalTests(unittest.TestCase):
    def setUp(self):
        self.lines = {name: r for name, _, r in source.sections(source.DATA)}

    def test_pilot_sources_and_reviewed_tiles(self):
        self.assertEqual(len(self.lines), 35)
        self.assertEqual(sum("width" in r for r in self.lines.values()), 6)
        self.assertEqual(sum(len(r.get("piers", [])) for r in self.lines.values()), 2)
        with TemporaryDirectory() as tmp:
            out = Path(tmp)
            source.stage(out)
            for path in out.rglob("*.json*"):
                self.assertEqual(
                    path.read_bytes(),
                    (source.BASE / path.relative_to(out)).read_bytes(),
                )
            with self.assertRaisesRegex(ValueError, "empty"):
                source.stage(out)
        with self.assertRaisesRegex(ValueError, "one source"):
            source.one({}, (0, 1, 2, 3))
        with self.assertRaisesRegex(ValueError, "one source"):
            source.one({"key": [[], []]}, "key")

    def test_eight_tracks_join_across_grid_and_only_three_cross_poplar(self):
        def xyz(name):
            return self.lines[name]["xyz"]

        for n, x in enumerate(
            [614.2, 622.6, 627.2, 635.4, 640, 648.2, 652.5, 661.1], 1
        ):
            key = f"terminal-{n}"
            self.assertEqual(xyz(key + "-north")[-1], xyz(key)[0])
            self.assertEqual(xyz(key)[-1], xyz(key + "-approach")[0])
            self.assertEqual(self.lines[key]["passage"], n <= 5)
            self.assertTrue(all(p[0] == x for p in xyz(key) if 140 < p[2] < 155))
            if n in (4, 7, 8):
                span = xyz(f"poplar-{n}")
                self.assertEqual(span[0][::2], xyz(key + "-approach")[-1][::2])
                self.assertEqual(span[-1][::2], xyz(key + "-south")[0][::2])
                self.assertEqual(xyz(key + "-south")[-1][-1], 500)
            else:
                self.assertLess(xyz(key + "-approach")[-1][-1], 316)
                self.assertNotIn(key + "-south", self.lines)

    def test_walnut_and_shifted_profile(self):
        for bridge, i, approach in [
            ("west", -1, "terminal-4-north"),
            ("middle", 0, "walnut-branch"),
            ("east", 0, "walnut-link"),
        ]:
            a = self.lines["walnut-" + bridge]["xyz"][i]
            b = self.lines[approach]["xyz"][-1 if bridge == "east" else 0]
            self.assertLess(math.dist(a, b), 0.06)
        west = self.lines["walnut-west"]
        self.assertGreater(
            west["landing_xz"][1], self.lines["terminal-4-north"]["xyz"][0][2]
        )
        self.assertEqual(
            source.shift_deck(
                [(0, 2, 0), (1, 3, 0), (4, 9, 0)], [(0, 0), (0, 4), (0, 8)]
            )[1],
            (0, 5, 4),
        )


class PackagingTests(unittest.TestCase):
    def test_tile_ownership_and_selection(self):
        assets, recipes = export.load()
        self.assertEqual(assets.keys(), recipes.keys())
        north = export.select(assets, ["rails-x0-z-1"])
        south = export.select(assets, ["rails-x0-z0"])
        self.assertFalse(north & south)
        self.assertEqual(north | south, export.select(assets, ["terminal-station"]))
        self.assertEqual(
            export.select(assets, ["rail-terminal-7"]), {"rail-terminal-7"}
        )
        self.assertIn("rail-walnut-east", north)
        self.assertIn("rail-poplar-8", south)
        with self.assertRaises(ValueError):
            export.select(assets, ["../terminal-station"])

    def test_missing_duplicate_and_misplaced_recipes_are_rejected(self):
        with TemporaryDirectory() as tmp:
            base = Path(tmp)
            source.stage(base)
            north = base / "network/rails-x0-z-1.jsonl"
            south = base / "network/rails-x0-z0.jsonl"
            data = north.read_bytes()
            first, rest = data.split(b"\n", 1)
            north.write_bytes(data + first + b"\n")
            with self.assertRaisesRegex(ValueError, "Unexpected"):
                export.load(base)
            north.write_bytes(rest)
            with self.assertRaisesRegex(ValueError, "Missing"):
                export.load(base)
            south.write_bytes(first + b"\n" + south.read_bytes())
            with self.assertRaisesRegex(ValueError, "Wrong tile"):
                export.load(base)

    def test_independent_section_archive_and_placement(self):
        with TemporaryDirectory() as tmp:
            path = Path(tmp)
            key = "rail-terminal-4"
            export.build([key], path)
            pack = path / export.CORRIDOR / key
            self.assertFalse((path / export.CORRIDOR / "scene.json").exists())
            (pack / "stale.glb").write_bytes(b"old")
            info = export.archive(pack, path, [key])
            archive = path / info["file"]
            self.assertEqual(info["sha256"], sha256(archive.read_bytes()).hexdigest())
            with ZipFile(archive) as z:
                self.assertEqual(len(z.namelist()), 6)
                scene = json.loads(z.read(key + "/scene.json"))
                placement = json.loads(z.read(key + "/placement.json"))
                member = scene["members"][0]
                self.assertEqual(member["matrix"], placement[key])
                self.assertTrue(
                    z.read(key + "/" + member["asset"] + ".glb").startswith(b"glTF")
                )
                self.assertNotIn(key + "/stale.glb", z.namelist())
            (pack / (key + ".glb")).unlink()
            with self.assertRaises(FileNotFoundError):
                export.archive(pack, path, [key])
