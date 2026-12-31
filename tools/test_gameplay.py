"""Checks at the public package boundary, independent of the model compiler."""

import json
import tempfile
import unittest
from pathlib import Path

import gameplay


class GameplayTests(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.folder = Path(scratch.name)
        self.meta = dict(id="us/ga/bibb/example", origin_game_xz=[7, 3])
        self.recipe = dict.fromkeys(
            "walls solids floors surfaces doors lamps lights motions paths cellars tops grades".split(),
            [],
        )

    def package(self, **options):
        gameplay.write(self.folder, self.meta, self.recipe, 1, 2, (5, 9), **options)
        return json.loads((self.folder / "gameplay.json").read_bytes())

    def test_exterior_omits_interior_channels_and_names(self):
        self.meta["name"] = "excluded"
        self.recipe.update(
            doors=[dict(id="excluded", label="excluded")],
            cellars=[["excluded", 1]], tops=[["excluded", 2]],
            names=["excluded"], rooms=["excluded"], grades=["excluded"],
            solids=[[[0, 0], [0, 1], [1, 1]]],
        )
        data = self.package(exterior=True)
        self.assertNotIn("excluded", json.dumps(data))
        self.assertEqual(data["solids"], self.recipe["solids"])
        self.assertEqual(data["area"], [1, 2, 9, 6])
        self.assertEqual(data["origin_game_xz"], [7, 3])
        self.assertTrue({"interior", "doors", "cellars", "tops"} <= set(data["missing"]))

    def test_report_missing_kinds_within_populated_channels(self):
        self.recipe.update(
            lights=[dict(kind="lamp")],
            surfaces=[dict(kind="stairs")],
            motions=[dict(kind="future", fallback="static")],
        )
        missing = set(self.package()["missing"])
        self.assertTrue({"window", "water", "bridge", "ramp", "emissive_windows"} <= missing)
        self.assertFalse({"stairs", "lights", "motions", "surfaces"} & missing)

    def test_unsafe_or_ambiguous_data_fails_before_writing(self):
        for key, value in [
            ("motions", [dict(kind="unknown")]),
            ("doors", [dict(id="one"), dict(id="one")]),
            ("floors", [dict(thick=float("nan"))]),
        ]:
            with self.subTest(key=key):
                self.recipe[key] = value
                with self.assertRaises(ValueError):
                    self.package()
                self.assertFalse((self.folder / "gameplay.json").exists())
                self.recipe[key] = []

    def test_catalog_keeps_hash_and_terrain_in_same_parcel(self):
        assets = dict(gameplay=dict(sha256="digest", bytes=42))
        gameplay.catalog(assets, self.meta["id"])
        self.assertEqual(assets["gameplay"], dict(
            sha256="digest", bytes=42, runtime_only=True,
            dependencies=[dict(parcel=self.meta["id"], asset="game-height")],
        ))
