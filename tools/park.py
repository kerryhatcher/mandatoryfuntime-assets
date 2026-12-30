"""Washington Park pilot. All heights come from the pinned game tile."""

import hashlib
import json
import math
import struct

from collections import defaultdict
import objects
import fiona
import numpy as np
import rasterio
import shapely as sh
import trimesh as tm
from affine import Affine
from PIL import Image
from pyproj import Transformer
from shapely.geometry import mapping, shape

# Inverse of tools/usgs.py::to_block at the game revision in manifest.json.
UX, UY = 0.81423298, -0.58053824
EAST = 111320 * math.cos(math.radians(32.8372))
NORTH = 110900
TO_STATE = Transformer.from_crs(4269, 2240, always_xy=True)
TO_WGS = Transformer.from_crs(2240, 4326, always_xy=True)


def projected(x, z):
    a, b = x - 3.1, -(z + 3.1)
    return TO_STATE.transform(
        -83.62823370 + (a * UX - b * UY) / EAST, 32.83779450 + (a * UY + b * UX) / NORTH
    )


def project_geometry(geo, transform):
    return sh.transform(geo, transform, interleaved=False)


def grid(pack, meta):
    raw = (pack / "ground.bin").read_bytes()
    assert hashlib.sha256(raw).hexdigest() == meta["crop_sha256"]
    step, x, z, w, h = struct.unpack_from("<5i", raw)
    assert step == 1
    heights = (
        np.frombuffer(raw, "<i2", offset=20).reshape(h, w) / 100 + meta["ground_y_m"]
    )
    # Affine tangent at the middle of the small crop. Pixel centers are game vertices.
    i, j = x + w // 2, z + h // 2
    origin = np.array(projected(i, j))
    a, d = projected(i + 1, j) - origin
    b, e = projected(i, j + 1) - origin
    transform = Affine(a, b, origin[0], d, e, origin[1]) * Affine.translation(-i, -j)
    for u in (x, x + w - 1):
        for v in (z, z + h - 1):
            assert math.dist(transform * (u, v), projected(u, v)) < 0.05  # US feet
    return x, z, heights, transform


def interpolate(heights, x, z):
    # Match src/map.rs::in_square, including the diagonal from right to down.
    i, j = np.floor(x).astype(int), np.floor(z).astype(int)
    u, v = x - i, z - j
    first, right, down, last = (
        heights[j, i],
        heights[j, i + 1],
        heights[j + 1, i],
        heights[j + 1, i + 1],
    )
    return np.where(
        u + v <= 1,
        first + (right - first) * u + (down - first) * v,
        last + (down - last) * (1 - u) + (right - last) * (1 - v),
    )


def terrain(heights, boundary):
    h, w = heights.shape
    assert sh.box(1, 1, w - 2, h - 2).contains(boundary)
    z, x = np.indices((h, w))
    coords = np.column_stack((x.ravel(), z.ravel()))
    k = np.arange(h * w).reshape(h, w)[:-1, :-1].ravel()
    faces = np.vstack(
        [np.column_stack((k, k + w, k + 1)), np.column_stack((k + 1, k + w, k + w + 1))]
    )
    triangles = sh.polygons(coords[faces])
    sh.prepare(boundary)
    inside = sh.contains(boundary, triangles)
    edge = sh.intersects(boundary, triangles) & ~inside
    pieces = sh.intersection(triangles[edge], boundary)
    clipped = sh.get_parts(sh.constrained_delaunay_triangles(pieces))
    outer = sh.get_coordinates(clipped).reshape(-1, 4, 2)[:, :3]
    xy = np.concatenate([coords[faces[inside]], outer])
    flat, indices = np.unique(xy.reshape(-1, 2), axis=0, return_inverse=True)
    y = interpolate(heights, *flat.T)
    mesh = tm.Trimesh(
        np.column_stack((flat[:, 0], y, flat[:, 1])),
        indices.reshape(-1, 3),
        process=False,
    )
    assert np.all(mesh.face_normals[:, 1] >= 0)
    return mesh


def write_vectors(folder, layers, snapshot):
    (folder / "park.gpkg").unlink(missing_ok=True)
    for name, (kind, features) in layers.items():
        collection = []
        schema = {
            "geometry": kind,
            "properties": {"asset_id": "str", "game_y_m": "float"},
        }
        with (
            fiona.Env(OGR_CURRENT_DATE=snapshot),
            fiona.open(
                folder / "park.gpkg",
                "w",
                driver="GPKG",
                layer=name,
                crs="EPSG:2240",
                schema=schema,
            ) as dst,
        ):
            for ident, geom, height in features:
                assert geom.is_valid and not geom.is_empty
                props = {"asset_id": ident, "game_y_m": height}
                dst.write({"geometry": mapping(geom), "properties": props})
                ll = sh.orient_polygons(project_geometry(geom, TO_WGS.transform))
                collection.append(
                    {
                        "type": "Feature",
                        "id": ident,
                        "geometry": mapping(ll),
                        "properties": props,
                    }
                )
        (folder / f"{name}.geojson").write_text(
            json.dumps({"type": "FeatureCollection", "features": collection}) + "\n"
        )


def polygonal(geom):
    parts = []
    stack = [geom]
    while stack:
        cur = stack.pop()
        if cur.is_empty:
            continue
        if cur.geom_type == "Polygon":
            if cur.area > 1e-9:
                parts.append(cur)
        elif cur.geom_type in ("MultiPolygon", "GeometryCollection"):
            stack.extend(sh.get_parts(cur))
    return sh.union_all(parts) if parts else sh.Polygon()


def scenery(heights, boundary, x, z):
    data, groups = objects.collect()

    def ring(points):
        return sh.Polygon(np.asarray(points) - [x, z]).buffer(0)

    cuts = sh.union_all([ring(outline) for outline, _ in data["cuts"]])
    # Extend the render surface to the painted islands and sign beside the parcel.
    islands = sh.union_all(
        [
            ring(outline)
            for name, _, outline, _ in data["surfaces"]
            if name in ("pavement-art", "east-paths")
        ]
    ).convex_hull
    apron = islands.buffer(3, quad_segs=3)
    ground = boundary.union(ring(data["lawn"])).union(apron).difference(cuts)
    layers = defaultdict(list)
    for name, rgb, outline, layer in data["surfaces"]:
        layers[name, rgb, layer].append(ring(outline))
    seen = {}
    areas = {}
    for key in sorted(layers, key=lambda k: (k[2], k[0], k[1]), reverse=True):
        name, rgb, layer = key
        area = polygonal(sh.union_all(layers[key]).difference(cuts))
        if area.is_empty:
            continue
        prior = seen.get(layer)
        if prior is not None and sh.intersects(area, prior):
            overlap = area.intersection(prior).area
            assert overlap <= 1e-3, (
                f"same-layer surface overlap on layer {layer} for {name}: {overlap:.6f} m^2"
            )
            area = polygonal(area.difference(prior))
            if area.is_empty:
                continue
        seen[layer] = area if prior is None else prior.union(area)
        areas[key] = area
    for name, rgb, layer in layers:
        area = areas.get((name, rgb, layer))
        if area is None:
            continue
        path = terrain(heights, area)
        path.apply_translation([x, layer * 0.009, z])
        path.visual.vertex_colors = np.array([*objects.colour(rgb), 1.0])
        groups[name].append(path)
    return terrain(heights, ground), groups, sh.box(*data["house"])


def build(pack, meta, game, gis):
    x, z, heights, transform = grid(pack, meta)
    ll = shape(json.loads((pack / "parcel.geojson").read_text()))
    parcel = project_geometry(
        ll, Transformer.from_crs(4326, 2240, always_xy=True).transform
    )
    pixel = transform * Affine.translation(x, z)
    boundary = project_geometry(parcel, lambda e, n: (~pixel) * (e, n))
    mesh = terrain(heights, boundary)
    rows, cols = np.indices(heights.shape)
    mask = sh.intersects_xy(boundary, cols, rows)
    raster = np.where(mask, heights, -9999).astype("float32")
    with rasterio.open(
        gis / "game-height.tif",
        "w",
        driver="COG",
        height=len(rows),
        width=rows.shape[1],
        count=1,
        dtype="float32",
        crs="EPSG:2240",
        nodata=-9999,
        transform=pixel * Affine.translation(-0.5, -0.5),
        compress="DEFLATE",
    ) as dst:
        dst.write(raster, 1)
        dst.update_tags(
            AREA_OR_POINT="Point",
            HEIGHT_REFERENCE=meta["height_reference"],
            GAME_COMMIT=meta["game_commit"],
        )
    contours = []
    for level in range(math.ceil(mesh.bounds[0, 1]), math.ceil(mesh.bounds[1, 1])):
        lines = tm.intersections.mesh_plane(mesh, [0, 1, 0], [0, level, 0])
        if len(lines):
            geom = sh.line_merge(
                sh.multilinestrings(sh.linestrings(lines[:, :, [0, 2]]))
            )
            geom = sh.multilinestrings(sh.get_parts(geom))
            contours.append(
                (
                    f"contour-{level}",
                    project_geometry(geom, lambda i, j: pixel * (i, j)),
                    level,
                )
            )
    ends = np.array(meta["bridge_game_xz"])
    center = ends.mean(axis=0)
    deck = float(interpolate(heights, *(center - [x, z])))
    crossing = sh.LineString([transform * tuple(p) for p in ends])
    assert parcel.contains(crossing)
    render, groups, house = scenery(heights, boundary, x, z)
    origin = meta["origin_game_xz"]
    mesh.apply_translation([x - origin[0], 0, z - origin[1]])
    # Seamless procedural albedo with a two-metre repeat.
    texture = np.random.default_rng(73).integers(-13, 14, (256, 256, 1))
    image = Image.fromarray((texture + [112, 137, 79]).astype("uint8"))
    image.save(game / "grass.png")
    mesh.visual = tm.visual.TextureVisuals(
        uv=mesh.vertices[:, [0, 2]] / 2,
        material=tm.visual.material.PBRMaterial(
            baseColorTexture=image, metallicFactor=0, roughnessFactor=1
        ),
    )
    mesh.export(game / "terrain.glb")
    render.apply_translation([x - origin[0], 0, z - origin[1]])
    render.visual = tm.visual.TextureVisuals(
        uv=render.vertices[:, [0, 2]] / 2, material=mesh.visual.material
    )
    scene = tm.Scene()
    scene.add_geometry(render, node_name="terrain", geom_name="terrain")
    anchors = []
    placements = {}
    for name, parts in sorted(groups.items()):
        model = tm.util.concatenate(parts)
        pivot = model.bounds.mean(axis=0)
        pivot[1] = model.bounds[0, 1]
        placement = np.eye(4)
        if name == "bridge-01":
            dx, dz = ends[1] - ends[0]
            placement = tm.transformations.rotation_matrix(
                -math.atan2(dz, dx), [0, 1, 0]
            )
            pivot = np.array([center[0], deck, center[1]])
        placement[:3, 3] = pivot
        inverse = np.linalg.inv(placement)
        wet = [part for part in parts if part.metadata.get("water")]
        if wet:
            model = tm.util.concatenate([p for p in parts if not p.metadata.get("water")])
            water = tm.util.concatenate(wet).apply_transform(inverse)
            child = dict(node_name=name + ".water", geom_name=name + ".water", parent_node_name=name)
        model.apply_transform(inverse)
        if wet:
            standalone = tm.Scene()
            standalone.add_geometry(model, node_name=name, geom_name=name)
            standalone.add_geometry(water, **child)
            standalone.export(game / f"{name}.glb")
        else:
            model.export(game / f"{name}.glb")
        anchors.append(
            (name, sh.Point(transform * (pivot[0], pivot[2])), float(pivot[1]))
        )
        placement[:3, 3] -= [origin[0], 0, origin[1]]
        placements[name] = placement.tolist()
        scene.add_geometry(model, node_name=name, geom_name=name, transform=placement)
        if wet:
            scene.add_geometry(water, **child)
    write_vectors(
        gis,
        {
            "parcel": ("MultiPolygon", [(meta["id"], parcel, None)]),
            "objects": ("Point", anchors),
            "modeled-buildings": (
                "Polygon",
                [
                    (
                        "stone-house",
                        project_geometry(house, lambda u, v: transform * (u, v)),
                        None,
                    )
                ],
            ),
            "footprints": ("MultiPolygon", []),
            "contours": ("MultiLineString", contours),
            "crossings": ("LineString", [("bridge-01", crossing, deck)]),
        },
        meta["snapshot_utc"],
    )
    scene.export(game / "scene.glb")
    placement_data = {
        **placements,
        "game_xz_origin": origin,
        "scene_xz_to_epsg2240": list(transform * Affine.translation(*origin))[:6],
        "units": "metres",
        "height_reference": meta["height_reference"],
    }
    (game / "placement.json").write_text(json.dumps(placement_data, indent=2) + "\n")
    nodes = [{"id": "scene", "kind": "scene", "asset": "scene.glb"}]
    for name in sorted(scene.graph.nodes_geometry):
        parent = scene.graph.transforms.parents[name]
        child = parent != scene.graph.base_frame
        position = scene.graph[name][0][:3, 3]
        nodes.append({
            "id": name,
            "kind": "water" if child else (name.rsplit("-", 1)[0] if name[-1].isdigit() else name),
            "parent": parent if child else "scene",
            "asset": (parent if child else name) + ".glb",
            "xyz_m": [round(float(v), 4) for v in position],
        })
    index = {"schema": 1, "parcel": meta, "bounds": ll.bounds, "nodes": nodes}
    (game / "parcel-index.json").write_text(json.dumps(index, indent=2) + "\n")
    return ll.bounds
