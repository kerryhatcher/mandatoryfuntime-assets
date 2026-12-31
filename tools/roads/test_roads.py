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

    def test_poplar_import_keeps_only_devices_with_local_supports(self):
        from unittest.mock import patch
        import import_poplar as source

        fixtures = [
            ("device", words, source.Point(*map(float, words[1:3])))
            for words in source.records(source.DATA / "street-devices.txt")
            if "from=walk-030" in words
        ]
        with patch.object(source, "features", return_value=fixtures):
            entries = source.prepare(source.ROOT)
        expected = {}
        for key, (path, _) in self.sources.items():
            for line in (path / "geometry/mod.rs").read_text().splitlines():
                if "from=walk-030" in line:
                    expected.setdefault(key, []).append(line.strip())
        actual = {
            key: [line for line in lines if line.startswith("s.device(")]
            for key, lines in entries.items()
            if any(line.startswith("s.device(") for line in lines)
        }
        self.assertEqual(set(expected), {13218318, 13218361, 81062762})
        self.assertEqual(actual, expected)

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
            for line in re.findall(r's\.device\("([^"]+)"\)', source):
                kind, x, z, *rest = line.split()
                if kind in ("pole", "mast", "light"):
                    posts.add((float(x), float(z)))
                if kind in ("wire", "span", "arm"):
                    endpoints.add((float(x), float(z)))
                if kind in ("wire", "span"):
                    endpoints.add(tuple(map(float, rest[:2])))
        self.assertTrue(rows and endpoints)
        self.assertEqual(endpoints - posts, set())


class StreetTests(unittest.TestCase):
    def test_covered_batches_do_not_discard_following_geometry(self):
        from pathlib import Path
        from tempfile import TemporaryDirectory

        with TemporaryDirectory() as tmp:
            raw = Path(tmp) / "test"
            raw.write_bytes(
                b'{}\n["street","Concrete",[1,1,1],2,0,0]\n'
                + bytes(48)
                + b'["street","Asphalt",[1,1,1],3,3,0]\n'
                + bytes(72)
                + bytes.fromhex("00000000 01000000 02000000")
            )
            _, groups = export.meshes.read(raw)
            self.assertEqual(len(groups["street"]), 1)
            self.assertEqual(groups["street"][0][-1].tolist(), [[0, 1, 2]])

    def test_tile_and_section_selection(self):
        import network

        tiles = network.load(export.packs(json.loads(export.ROUTE.read_bytes())))
        self.assertEqual(len(tiles), 297)
        self.assertEqual(sum(map(len, tiles.values())), 23924)
        self.assertEqual(
            network.select(tiles, ["636327883"]),
            network.select(tiles, ["road-636327883"]),
        )
        self.assertIn(
            "road-636327883",
            network.select(tiles, ["streets-x-1-z1"])["streets-x-1-z1"],
        )
        for bad in (
            "../poplar",
            "--bundle",
            "road-81063194",
            "intersection-13219016",
            "intersection-13219116",
        ):
            # The three buried sections are entirely within the bus station underpass.
            with self.assertRaises(ValueError):
                network.select(tiles, [bad])

    def test_third_and_cherry_and_craft_corrections(self):
        import network

        def commands(kind, tile, key, op):
            path = network.ROOT / kind / network.SCOPE / "network" / (tile + ".jsonl")
            row = next(
                r
                for r in map(json.loads, path.read_bytes().splitlines())
                if r[0] == key
            )
            return [points for name, _, points in row[1:] if name == op]

        cherry = ("roads", "streets-x0-z0", "road-81084174")
        self.assertEqual(len(commands(*cherry, "slab")), 24)
        self.assertIn([[227.3, 141.8]], commands(*cherry, "car"))
        self.assertIn([[222.4, 155.7]], commands(*cherry, "lamp"))
        self.assertNotIn([[223.3, 153.6]], commands(*cherry, "lamp"))
        craft = ("intersections", "streets-x-2-z0", "intersection-13218213")
        self.assertEqual(len(commands(*craft, "Concrete")), 1)

    def test_attached_fixtures_ship_with_their_support(self):
        import import_network as source

        devices = {
            next(word[3:] for word in words if word.startswith("id=")): words
            for words in source.records(source.DATA / "street-devices.txt")
            if any(word.startswith("id=") for word in words)
        }
        mounted = {k for k, row in devices.items() if any(w.startswith("mount=") for w in row)}
        self.assertEqual(len(mounted), 4)
        for kind in ("roads", "intersections"):
            folder = source.ROOT / kind / source.SCOPE
            for path in folder.glob("*/geometry/mod.rs"):
                rows = re.findall(r's\.device\("([^"]+)"\)', path.read_text())
                for row in rows:
                    ident = row.split("id=")[-1]
                    if ident in mounted:
                        self.assertEqual(row.split(), devices[ident])
                        self.assertIn("mount=pole", row)
                        self.assertIn(["pole", *row.split()[1:3]], [r.split()[:3] for r in rows])
                        mounted.remove(ident)
        tile = source.BASE / "network/streets-x-1-z0.jsonl"
        for key, *commands in map(json.loads, tile.read_bytes().splitlines()):
            for op, ident, points in commands:
                if op == "device" and ident in mounted:
                    self.assertIn("mount=lamp", devices[ident])
                    self.assertEqual(points[0], list(map(float, devices[ident][1:3])))
                    self.assertIn(points, [p for name, _, p in commands if name == "lamp"], key)
                    mounted.remove(ident)
        self.assertFalse(mounted)

    def test_network_owns_each_surface_and_fixture_once(self):
        from collections import Counter
        import import_network as source
        import network

        index = json.loads((network.BASE / "network.json").read_bytes())
        ways = json.loads((network.BASE / "ways.json").read_bytes())
        pending = index["assets"]
        posts, rows, _ = source.poplar()
        counts = Counter()
        for kind in ("road", "intersection"):
            folder = network.ROOT / (kind + "s") / network.SCOPE / "network"
            for path in folder.glob("*.jsonl"):
                for line in path.read_bytes().splitlines():
                    key, *commands = json.loads(line)
                    self.assertTrue(key.startswith(kind + "-"))
                    meta = pending.pop(key)
                    self.assertEqual(meta["tile"], path.stem)
                    for way in meta.get("osm_way_ids", []):
                        self.assertIn(str(way), ways)
                    self.assertTrue(
                        any(op in ("Asphalt", "bridge") for op, _, _ in commands), key
                    )
                    for op, arg, points in commands:
                        counts[op] += 1
                        if op == "device":
                            self.assertNotIn(arg, posts)
                            posts.add(arg)
                        if op == "slab":
                            self.assertNotIn(arg, rows)
                            rows.add(arg)
                        if op == "Asphalt" and path.stem == "streets-x0-z0":
                            poly = source.sh.Polygon(points)
                            self.assertLess(
                                poly.buffer(0).intersection(source.UNDERPASS).area,
                                0.001,
                                key,
                            )
        self.assertEqual(len(pending), 0)
        self.assertEqual(rows, set(range(856)))
        self.assertEqual(
            posts, {arg for op, arg, _ in source.objects(set()) if op == "device"}
        )
        self.assertEqual(len(posts), 1574)
        self.assertEqual(counts["device"], index["source_counts"]["device"])
        for kind, n in dict(bridge=148, pier=380, hydrant=4201).items():
            self.assertEqual(counts[kind], n)


class SharedAssetTests(unittest.TestCase):
    def test_archives_include_each_current_dependency_once(self):
        from tempfile import TemporaryDirectory
        from pathlib import Path
        import network

        with TemporaryDirectory() as tmp:
            pack = Path(tmp)
            scene = pack / "scene.json"
            scene.write_text(
                json.dumps(
                    {
                        "members": [
                            {"asset": name}
                            for name in ("road-1", "road-1-car-01", "post", "post")
                        ]
                    }
                )
            )
            (pack / "stale.glb").touch()
            self.assertCountEqual(
                [p.name for p in network.section_files(pack) if p.suffix == ".glb"],
                ["road-1.glb", "road-1-car-01.glb", "post.glb"],
            )
            scene.write_text('{"members":[{"asset":"../other"}]}')
            with self.assertRaisesRegex(ValueError, "Invalid street assets"):
                network.section_files(pack)

    def test_street_archive_requires_current_observations(self):
        from pathlib import Path
        from tempfile import TemporaryDirectory
        import network
        import observations

        with TemporaryDirectory() as tmp:
            pack = Path(tmp) / "81084174"
            pack.mkdir()
            (pack / "manifest.json").write_text('{"kind":"road"}')
            (pack / "scene.json").write_text('{"members":[{"asset":"road-1"}]}')
            with self.assertRaisesRegex(ValueError, "stale observations"):
                network.section_files(pack)
            observations.write_layer(network.BASE / pack.name, pack)
            self.assertIn(pack / observations.LAYER, network.section_files(pack))

    def test_same_street_mesh_shares_a_file_but_keeps_placements_and_paint(self):
        from tempfile import TemporaryDirectory
        from pathlib import Path
        import trimesh

        meshes = {}
        nodes = [{"id": "scene"}]
        for i, shade in enumerate((20, 20, 40)):
            name = f"road-1-lamp-{i}"
            shape = trimesh.creation.box()
            shape.visual.vertex_colors = [shade, 10, 10, 255]
            meshes[name] = shape
            nodes.append(
                dict(
                    id=name,
                    asset=name + ".glb",
                    model="lighting/posts/simple",
                    xyz_m=[0, 0, 10 * i],
                )
            )
        index = dict(nodes=nodes, parcel=dict(id="test", origin_game_xz=[0, 0]))
        with TemporaryDirectory() as tmp:
            dest = Path(tmp)
            export.meshes.write_pack(
                dest, dest, index, meshes, "street-index.json", reuse=True
            )
            a, b, c = json.loads((dest / "scene.json").read_bytes())["members"]
            self.assertEqual(a["asset"], b["asset"])
            self.assertNotEqual(a["asset"], c["asset"])
            self.assertNotEqual(a["node"], b["node"])
            self.assertEqual(b["matrix"][2][3], 10)
            self.assertEqual(len(list(dest.glob("*.glb"))), 2)
            self.assertEqual(nodes[2]["asset"], a["asset"] + ".glb")

    def test_clipped_section_keeps_visible_object_without_a_surface(self):
        from pathlib import Path
        from tempfile import TemporaryDirectory
        from unittest.mock import patch
        import network
        import numpy as np

        key = "road-osm-1596048304"
        lamp = key + "-county-light-01"
        meta = {
            "module": key,
            "origin_game_xz": [300, 268],
            "id": "us/ga/bibb/roads/osm-1596048304",
        }
        info = {"module": key, "shared_models": {lamp: "lighting/posts/historic"}}
        triangle = (
            np.eye(3),
            np.eye(3),
            np.full((3, 4), 255, dtype="u1"),
            np.array([[0, 1, 2]]),
        )
        with TemporaryDirectory() as tmp, patch.object(network.meshes, "read") as read:
            pack = Path(tmp)
            read.return_value = (info, {lamp: [triangle]})
            network.write_section(pack, pack, meta, pack)
            members = json.loads((pack / "scene.json").read_bytes())["members"]
            self.assertEqual([m["node"] for m in members], [lamp])
            for invalid in ({}, {key: [triangle]}, {"unexpected": [triangle]}):
                read.return_value = (info, invalid)
                with self.assertRaisesRegex(ValueError, "Missing geometry"):
                    network.write_section(pack, pack, meta, pack)
