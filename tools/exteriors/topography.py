"""Clip the game's graded triangles, metre samples and contours to a site."""

import json
import math
from functools import cache
from pathlib import Path

import numpy as np
import rasterio
import shapely as sh
import trimesh as tm
from affine import Affine
from shapely.affinity import affine_transform, translate
from shapely.geometry import mapping, shape
from site_boundary import read_site
from terrain import GAME_TO_WGS, cog


@cache
def county():
    features = json.loads(Path(__file__).with_name("boundaries.geojson").read_text())[
        "features"
    ]
    return {f["id"]: f for f in features}


def footprint(index, meshes, pack=None):
    meta = index["parcel"]
    if "site_boundary" in meta:
        land, feature = read_site(pack, meta, index["bounds"])
        return affine_transform(land, (~GAME_TO_WGS).to_shapely()), "site-boundary", [feature]
    ids = meta["parcel_ids"]
    if ids and all(i in county() for i in ids):
        features = [county()[i] for i in ids]
        land = sh.union_all([shape(f["geometry"]) for f in features])
        if land.is_valid and land.intersects(sh.box(*index["bounds"])):
            return (
                affine_transform(land, (~GAME_TO_WGS).to_shapely()),
                "parcel",
                features,
            )
    # Missing, incomplete or mismatched county coverage: stay within the
    # modeled site's own game-space envelope and explicitly mark its origin.
    bounds = np.vstack(
        [meshes[n["id"]].bounds + n["xyz_m"] for n in index["nodes"][1:]]
    )[:, [0, 2]]
    bounds += meta["origin_game_xz"]
    land = sh.box(*np.floor(bounds.min(0)), *np.ceil(bounds.max(0)))
    ll = affine_transform(land, GAME_TO_WGS.to_shapely())
    return (
        land,
        "model-extent",
        [
            dict(
                type="Feature",
                id=meta["id"],
                properties=dict(
                    source="Model extent only, not a surveyed parcel boundary"
                ),
                geometry=mapping(sh.orient_polygons(ll)),
            )
        ],
    )


def sample(process, land):
    west, north, east, south = land.bounds
    x, z = math.floor(west / 5) * 5, math.floor(north / 5) * 5
    w, h = math.ceil(east / 5) * 5 - x + 1, math.ceil(south / 5) * 5 - z + 1
    process.stdin.write((json.dumps([x, z, w, h]) + "\n").encode())
    process.stdin.flush()
    heights = np.frombuffer(process.stdout.read(w * h * 4), "<f4").reshape(h, w)
    fine = np.frombuffer(process.stdout.read((w // 5) * (h // 5)), np.bool_).reshape(
        h // 5, w // 5
    )
    return x, z, heights, fine


def surface(grid, fine, land):
    # Keep the game's 5 m cells in coarse territory. Only boundary triangles
    # need polygon intersection. Both resolutions split from +X to +Z.
    sh.prepare(land)
    inside = []
    clipped = []
    width = grid.shape[1]
    for step, mask in [(5, ~fine), (1, fine)]:
        rows, cols = np.nonzero(mask)
        if step == 1:
            offsets = np.arange(25)
            rows = (rows[:, None] * 5 + offsets // 5).ravel()
            cols = (cols[:, None] * 5 + offsets % 5).ravel()
        for start in range(0, len(rows), 32768):
            i = cols[start : start + 32768] * step
            j = rows[start : start + 32768] * step
            cells = sh.box(i, j, i + step, j + step)
            full = sh.covers(land, cells)
            edge = ~full & sh.intersects(land, cells)
            faces = (j * width + i)[:, None, None] + step * np.array(
                [[0, width, 1], [1, width, width + 1]]
            )
            inside.append(faces[full].reshape(-1, 3))
            if edge.any():
                ids = faces[edge].reshape(-1, 3)
                triangles = sh.polygons(np.stack([ids % width, ids // width], axis=2))
                parts = sh.get_parts(sh.intersection(triangles, land))
                polygons = parts[sh.get_type_id(parts) == 3]
                cut = sh.get_parts(sh.constrained_delaunay_triangles(polygons))
                clipped.append(sh.get_coordinates(cut).reshape(-1, 4, 2)[:, :3])
    flat, faces = np.unique(np.concatenate(inside).ravel(), return_inverse=True)
    points = np.column_stack((flat % width, grid.ravel()[flat], flat // width))
    faces = faces.reshape(-1, 3)
    if clipped:
        xy, indices = np.unique(
            np.concatenate(clipped).reshape(-1, 2), axis=0, return_inverse=True
        )
        x, z = xy.T
        i = np.minimum(x.astype(int), width - 2)
        j = np.minimum(z.astype(int), len(grid) - 2)
        step = np.where(fine[j // 5, i // 5], 1, 5)
        i, j = i // step * step, j // step * step
        u, v = (x - i) / step, (z - j) / step
        a, b, c, d = (
            grid[j, i],
            grid[j, i + step],
            grid[j + step, i],
            grid[j + step, i + step],
        )
        y = np.where(
            u + v <= 1,
            a + (b - a) * u + (c - a) * v,
            d + (c - d) * (1 - u) + (b - d) * (1 - v),
        )
        faces = np.vstack([faces, indices.reshape(-1, 3) + len(points)])
        points = np.vstack([points, np.column_stack([x, y, z])])
    mesh = tm.Trimesh(points, faces, process=False)
    mesh.merge_vertices()
    mesh.update_faces(mesh.nondegenerate_faces(height=1e-7))
    mesh.remove_unreferenced_vertices()
    if mesh.is_empty or not math.isclose(
        mesh.area_faces @ mesh.face_normals[:, 1], land.area, rel_tol=1e-6, abs_tol=1e-5
    ):
        raise ValueError("Terrain triangles do not cover the footprint")
    return mesh


def contours(mesh, transform):
    y = mesh.vertices[:, 1]
    low, high = y[mesh.faces].min(1), y[mesh.faces].max(1)
    for level in range(math.ceil(y.min()), math.ceil(y.max())):
        ids = np.flatnonzero((low <= level) & (high > level))
        if not len(ids):
            continue
        lines = tm.intersections.mesh_plane(
            mesh, [0, 1, 0], [0, level, 0], local_faces=ids, cached_dots=y - level
        )
        if not len(lines):
            continue
        segments = sh.linestrings(lines[:, :, [0, 2]].round(6))
        merged = sh.line_merge(sh.multilinestrings(segments[sh.length(segments) > 0]))
        if merged.is_empty:
            continue
        ll = affine_transform(merged, transform.to_shapely())
        yield dict(
            type="Feature",
            id=f"contour-{level}",
            properties=dict(game_y_m=level),
            geometry=mapping(ll),
        )


def write(folder, index, meshes, process, pack=None):
    folder.mkdir(exist_ok=True, parents=True)
    meta = index["parcel"]
    land, kind, features = footprint(index, meshes, pack)
    if kind == "site-boundary":
        index["bounds"] = shape(features[0]["geometry"]).bounds
    x, z, grid, fine = sample(process, land)
    land = translate(land, -x, -z)
    transform = GAME_TO_WGS @ Affine.translation(x, z)
    mesh = surface(grid, fine, land)
    mask = sh.intersects_xy(
        land, np.arange(grid.shape[1]), np.arange(len(grid))[:, None]
    )
    data = np.where(mask, grid, -9999).astype("float32")
    path = folder / "game-height.tif"
    cog(
        path,
        data,
        transform,
        nodata=-9999,
        GAME_COMMIT=meta["game_commit"],
        COVERAGE=kind,
        FIRST_X=x,
        FIRST_Z=z,
    )
    with rasterio.open(path) as src:
        if not np.array_equal(src.read(1), data) or not mask.any():
            raise ValueError(f"Elevation mismatch: {path}")
    for name, items in [
        (kind, features),
        ("contours", list(contours(mesh, transform))),
    ]:
        (folder / f"{name}.geojson").write_text(
            json.dumps(
                dict(type="FeatureCollection", features=items),
                separators=(",", ":"),
                allow_nan=False,
            )
            + "\n"
        )
    ox, oz = meta["origin_game_xz"]
    mesh.apply_translation([x - ox, 0, z - oz])
    # Linear RGB bytes, matching the exterior mesh palette.
    rgb = meta.get("terrain_color", [51, 72, 25])
    if len(rgb) != 3 or any(type(c) is not int or not 0 <= c <= 255 for c in rgb):
        raise ValueError(f"Invalid terrain_color in {pack}")
    mesh.visual.vertex_colors = [*rgb, 255]
    meshes["terrain"] = mesh
    index["nodes"].append(
        dict(
            id="terrain",
            kind="terrain",
            parent="scene",
            asset="terrain.glb",
            xyz_m=[0, 0, 0],
        )
    )
    index["terrain_coverage"] = kind
    return x, z, grid.shape
