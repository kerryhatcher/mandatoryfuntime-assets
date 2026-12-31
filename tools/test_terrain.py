import io
import json
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace

import numpy as np
import rasterio
import shapely as sh
from exteriors import topography as topo
from shapely.affinity import affine_transform
from shapely.geometry import mapping
from terrain import GAME_TO_WGS


class TerrainTests(unittest.TestCase):
    def test_graded_grid_mask_and_mesh(self):
        # Force a non-planar cell with a known diagonal, clipped through its middle.
        grid = np.zeros((6, 6), dtype="<f4")
        grid[2, 2] = 4
        fine = np.ones((1, 1), dtype=bool)
        land = sh.box(1.25, 1.25, 3.5, 3.5)
        ll = affine_transform(land, GAME_TO_WGS.to_shapely())
        stream = SimpleNamespace(
            stdin=io.BytesIO(), stdout=io.BytesIO(grid.tobytes() + fine.tobytes())
        )
        meta = dict(parcel_ids=["lot"], origin_game_xz=[1, 1], game_commit="test")
        index = dict(parcel=meta, nodes=[], bounds=ll.bounds)
        meshes = {}
        from unittest.mock import patch

        with (
            tempfile.TemporaryDirectory() as tmp,
            patch.object(
                topo,
                "county",
                return_value={
                    "lot": dict(type="Feature", geometry=mapping(ll), properties={})
                },
            ),
        ):
            topo.write(Path(tmp), index, meshes, stream)
            self.assertEqual(json.loads(stream.stdin.getvalue()), [0, 0, 6, 6])
            with rasterio.open(Path(tmp) / "game-height.tif") as src:
                self.assertEqual(src.tags(ns="IMAGE_STRUCTURE")["LAYOUT"], "COG")
                self.assertEqual(src.compression.name.lower(), "zstd")
                self.assertEqual(src.crs.to_epsg(), 4326)
                np.testing.assert_allclose(
                    src.xy(2, 2), GAME_TO_WGS @ (2, 2), atol=1e-10, rtol=0
                )
                heights = src.read(1, masked=True)
                self.assertEqual(heights.count(), 4)
                self.assertEqual(heights[2, 2], 4)
            vertices = meshes["terrain"].vertices
            self.assertTrue(
                np.any(np.all(np.isclose(vertices, [0.25, 0, 0.25]), axis=1))
            )
            self.assertTrue(np.any(np.all(np.isclose(vertices, [1, 4, 1]), axis=1)))
            lines = json.loads((Path(tmp) / "contours.geojson").read_text())["features"]
            self.assertIn(2, [f["properties"]["game_y_m"] for f in lines])

    def test_coarse_and_fine_with_hole(self):
        grid = np.zeros((6, 11), dtype="<f4")
        land = sh.box(0, 0, 10, 5).difference(sh.box(6, 1, 7, 2))
        mesh = topo.surface(grid, np.array([[False, True]]), land)
        self.assertAlmostEqual(mesh.area, 49)
        self.assertEqual(len(mesh.faces), 2 + 2 * 24)

    def test_missing_county_polygon(self):
        meta = dict(id="test", parcel_ids=[], origin_game_xz=[100, 200])
        index = dict(parcel=meta, nodes=[{}, dict(id="house", xyz_m=[2, 0, 3])])
        house = SimpleNamespace(bounds=np.array([[-1.0, 0.0, -1.0], [1.0, 2.0, 1.0]]))
        land, kind, _ = topo.footprint(index, {"house": house})
        self.assertEqual(kind, "model-extent")
        self.assertEqual(land.bounds, (101, 202, 103, 204))

    def test_apply_grades_and_shoulder_refinement(self):
        import park

        # Sloped 1 m grid: height rises linearly in +x from 0 to 8 m.
        heights = np.broadcast_to(np.arange(9, dtype=float), (9, 9)).copy()
        grade = {
            "name": "test-walk",
            "shoulder": 1.5,
            "quads": [
                {
                    "outline": [[3.0, 2.0], [3.0, 6.0], [5.0, 6.0], [5.0, 2.0]],
                    "heights": [4.0, 4.0],
                }
            ],
            "edges": [
                [3.0, 2.0, 3.0, 6.0, 4.0, 4.0],
                [5.0, 2.0, 5.0, 6.0, 4.0, 4.0],
                [3.0, 2.0, 5.0, 2.0, 4.0, 4.0],
                [3.0, 6.0, 5.0, 6.0, 4.0, 4.0],
            ],
        }
        gx = np.array([5.0, 5.75, 6.5, 7.5])
        gz = np.array([4.0, 4.0, 4.0, 4.0])
        raw = gx.copy()
        graded = park.apply_grades(gx, gz, raw, [grade])
        # On edge -> exact target 4.0; halfway across shoulder -> smoothstep(0.5)=0.5;
        # at/beyond shoulder -> unchanged raw height.
        np.testing.assert_allclose(graded, [4.0, 4.875, 6.5, 7.5], atol=1e-12)

        land = sh.box(1.0, 1.0, 7.0, 7.0).difference(sh.box(3.0, 2.0, 5.0, 6.0))
        raw_mesh = park.terrain(heights, land)
        graded_mesh = park.terrain(heights, land, grade_offset=(0.0, 0.0), grades=[grade])
        self.assertGreater(len(graded_mesh.faces), len(raw_mesh.faces))
        # Boundary vertices on x=5, z in [2,6] sit flush at target height 4.0.
        v = graded_mesh.vertices
        on_east_edge = (np.abs(v[:, 0] - 5.0) < 1e-6) & (v[:, 2] >= 2.0) & (v[:, 2] <= 6.0)
        self.assertTrue(np.any(on_east_edge))
        np.testing.assert_allclose(v[on_east_edge, 1], 4.0, atol=1e-6)

    def test_authored_site(self):
        triangle = sh.Polygon([(0, 0), (10, 0), (0, 10)])
        land = triangle.difference(sh.box(1, 1, 2, 2))
        ll = affine_transform(land, GAME_TO_WGS.to_shapely())
        meta = dict(
            id="site-test",
            parcel_ids=["existing"],
            site_boundary="site-boundary.geojson",
        )
        index = dict(parcel=meta, bounds=ll.bounds)
        with tempfile.TemporaryDirectory() as tmp:
            pack = Path(tmp)
            path = pack / meta["site_boundary"]
            with self.assertRaises(FileNotFoundError):
                topo.footprint(index, {}, pack)
            feature = dict(
                type="Feature",
                id=meta["id"],
                geometry=mapping(ll),
                properties=dict(source="fixture", trace_date="2026-12-30"),
            )
            path.write_text(json.dumps(feature))
            for ids in ([], ["existing"]):
                meta["parcel_ids"] = ids
                actual, kind, _ = topo.footprint(index, {}, pack)
                self.assertEqual(kind, "site-boundary")
                self.assertLess(actual.symmetric_difference(land).area, 1e-6)
                self.assertFalse(actual.covers(sh.Point(9, 9)))
            for change in [
                dict(id="wrong"),
                dict(geometry=mapping(sh.box(0, 0, 1, 1))),
                dict(geometry=mapping(sh.Point(*ll.bounds[:2]))),
            ]:
                path.write_text(json.dumps(feature | change))
                with self.assertRaises(ValueError):
                    topo.footprint(index, {}, pack)

    def test_real_site_edges(self):
        root = Path(__file__).resolve().parents[1] / "parcels/us/ga/bibb"

        def load(key):
            pack = root / key
            index = json.loads((pack / "parcel-index.json").read_text())
            meta = json.loads((pack / "manifest.json").read_text())
            self.assertEqual(index["parcel"], meta)
            land, kind, _ = topo.footprint(index, {}, pack)
            self.assertEqual(kind, "site-boundary")
            return land.buffer(0.001)

        plaza = load("site-triangle-plaza")
        self.assertTrue(plaza.covers(sh.Point(2.107, 33.936)))
        self.assertFalse(plaza.covers(sh.Point(-20, 10)))
        self.assertTrue(plaza.covers(sh.Point(-25.4, 56.2)))
        park = load("Q073-0648")
        self.assertTrue(park.covers(sh.Point(-779.78, 420.88)))
        self.assertTrue(load("site-att-georgia-ave").covers(sh.Point(-696, 136)))
        self.assertTrue(load("R073-0283").covers(sh.Point(335, 26)))
        median = load("site-poplar-park-first-st")
        self.assertTrue(median.covers(sh.Point(-61.2, 326)))
        self.assertFalse(median.covers(sh.Point(-100, 318)))

    def test_triangle_plaza_indexes_shared_trees(self):
        pack = Path(__file__).resolve().parents[1] / "parcels/us/ga/bibb/site-triangle-plaza"
        index = json.loads((pack / "parcel-index.json").read_text())
        self.assertEqual(index["terrain_coverage"], "site-boundary")
        model = "vegetation/trees/column"
        self.assertIn(model, index.get("shared_models", {}))
        trees = [node for node in index["nodes"] if node.get("model") == model]
        # Nine plaza trees and seven edge trees have independent placements.
        self.assertEqual(len({tree["asset"] for tree in trees}), 16)
        self.assertEqual(len({tuple(tree["xyz_m"]) for tree in trees}), 16)

    def test_washington_park_east_garden(self):
        import park

        pack = Path(__file__).resolve().parents[1] / "parcels/us/ga/bibb/Q073-0648"
        meta = json.loads((pack / "manifest.json").read_text())
        index = json.loads((pack / "parcel-index.json").read_text())
        nodes = {n["id"]: n for n in index["nodes"]}
        for nid in (
            "east-garden-steps",
            "east-garden-bench",
            "east-garden-markers",
            "garden-fountain",
            "garden-fountain.water",
            "bare-tree-08",
            "bare-tree-09",
        ):
            self.assertIn(nid, nodes)
        self.assertEqual(nodes["garden-fountain.water"]["parent"], "garden-fountain")
        self.assertEqual(nodes["garden-fountain.water"]["kind"], "water")
        self.assertEqual(nodes["bare-tree-08"]["model"], "vegetation/trees/bare")
        self.assertEqual(nodes["bare-tree-09"]["model"], "vegetation/trees/bare")

        x, z, heights, transform = park.grid(pack, meta)
        from affine import Affine
        from pyproj import Transformer

        ll, _ = park.read_site(pack, meta, index["bounds"])
        project = Transformer.from_crs(4326, 2240, always_xy=True).transform
        parcel = park.project_geometry(ll, project)
        pixel = transform * Affine.translation(x, z)
        boundary = park.project_geometry(parcel, lambda e, n: (~pixel) * (e, n))

        render, groups, data = park.scenery(heights, boundary, x, z, pack, "park")
        for group_id in (
            "east-garden-steps",
            "east-garden-bench",
            "east-garden-markers",
            "garden-fountain",
            "bare-tree-08",
            "bare-tree-09",
        ):
            self.assertIn(group_id, groups)
            self.assertTrue(groups[group_id])
        self.assertTrue(
            any(part.metadata.get("water") for part in groups["garden-fountain"])
        )
        self.assertTrue(
            any(not part.metadata.get("water") for part in groups["garden-fountain"])
        )
        self.assertEqual(data["shared_models"]["bare-tree-08"], "vegetation/trees/bare")
        self.assertEqual(data["shared_models"]["bare-tree-09"], "vegetation/trees/bare")

        self.assertNotIn("curved-bench", groups)
        for node in ("college-sign", "college-wall", "college-directory", "college-bin", "college-bear"):
            self.assertIn(node, groups)
            self.assertIn(node, nodes)
        for node in ("fountain", "fountain-02", "fountain-03", "fountain-04", "fountain-05"):
            recipes = {part.metadata.get("recipe") for part in groups[node]}
            self.assertTrue({"RealRock", "RealFall"} <= recipes)
            self.assertEqual(nodes[node + ".water"]["parent"], node)
        wall = {part.metadata.get("recipe") for part in groups["red-wall"]}
        self.assertTrue({"RealRedStucco", "RealCapBrick", "RealLanding"} <= wall)
        self.assertIn("RealMyrtle", {part.metadata.get("recipe") for part in groups["bare-tree-10"]})
        self.assertEqual(len(data["lawn"]), 16)

        # Terrain is cut cleanly beneath the east garden stone steps.
        tris = render.vertices[render.faces]
        tri_gx = tris[:, :, 0].mean(axis=1) + x
        tri_gz = tris[:, :, 2].mean(axis=1) + z
        near_steps = ((tri_gx + 788.32) ** 2 + (tri_gz - 382.82) ** 2) < 0.35**2
        self.assertEqual(int(near_steps.sum()), 0)

        # Circular brick patio at the end of SIDE_WALK is present in east-paths.
        patio_verts = np.vstack([m.vertices for m in groups["east-paths"]])
        on_patio = (
            ((patio_verts[:, 0] + 781.3) ** 2 + (patio_verts[:, 2] - 367.8) ** 2)
            <= 1.9**2
        )
        self.assertGreater(int(on_patio.sum()), 20)

    def test_east_playground_features(self):
        """Upper east terraced playground (01798649915086959812) sits inside site-boundary with anchored equipment."""
        import park
        from affine import Affine
        from pyproj import Transformer
        from shapely.geometry import Point

        pack = Path("parcels/us/ga/bibb/Q073-0648")
        meta = json.loads((pack / "manifest.json").read_text())
        index = json.loads((pack / "parcel-index.json").read_text())
        nodes = {n["id"]: n for n in index["nodes"]}
        for nid in (
            "east-playground-wall",
            "east-playground-ground",
            "playground-gates",
            "playground-bench",
            "playground-steps",
            "playground-seesaw",
            "playground-rider",
            "playground-climber",
            "playground-frame",
            "tree-27",
        ):
            self.assertIn(nid, nodes)
        self.assertEqual(nodes["playground-bench"]["model"], "furniture/benches/slatted")
        self.assertEqual(nodes["tree-27"]["model"], "vegetation/trees/broadleaf")

        x, z, heights, transform = park.grid(pack, meta)

        ll, _ = park.read_site(pack, meta, index["bounds"])
        project = Transformer.from_crs(4326, 2240, always_xy=True).transform
        parcel = park.project_geometry(ll, project)
        pixel = transform * Affine.translation(x, z)
        boundary = park.project_geometry(parcel, lambda e, n: (~pixel) * (e, n))

        render, groups, data = park.scenery(heights, boundary, x, z, pack, "park")
        expected_nodes = (
            "east-playground-wall",
            "east-playground-ground",
            "playground-gates",
            "playground-bench",
            "playground-steps",
            "playground-seesaw",
            "playground-rider",
            "playground-climber",
            "playground-frame",
            "tree-27",
        )
        for group_id in expected_nodes:
            self.assertIn(group_id, groups)
            self.assertTrue(groups[group_id])
        self.assertEqual(data["shared_models"]["playground-bench"], "furniture/benches/slatted")
        self.assertEqual(data["shared_models"]["tree-27"], "vegetation/trees/broadleaf")

        # Every playground equipment node sits inside site-boundary and anchors at or below terrain.
        for group_id in (
            "playground-gates",
            "playground-bench",
            "playground-steps",
            "playground-seesaw",
            "playground-rider",
            "playground-climber",
            "playground-frame",
        ):
            verts = np.vstack([m.vertices for m in groups[group_id]])
            cx, cz = float(verts[:, 0].mean()), float(verts[:, 2].mean())
            self.assertTrue(
                boundary.contains(Point(cx - x, cz - z)),
                f"{group_id} center ({cx:.2f}, {cz:.2f}) falls outside site-boundary",
            )
            ground_y = park.interpolate(heights, cx - x, cz - z)
            self.assertLessEqual(
                float(verts[:, 1].min()),
                ground_y + 0.05,
                f"{group_id} appears to float above terrain",
            )

        # East fence no longer blocks the playground brick approach around (-783.5, 395.0).
        fence_verts = np.vstack([m.vertices for m in groups["east-fence"]])
        blocking = (fence_verts[:, 0] > -785.0) & (fence_verts[:, 2] > 392.0)
        self.assertEqual(int(blocking.sum()), 0)

