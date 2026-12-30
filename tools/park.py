"""Parcel mesh and GIS exports. Heights come from pinned game tiles."""

import hashlib
import json
import math
import struct

from collections import defaultdict
from pathlib import Path
import objects
import materials
import shared
import fiona
import numpy as np
from terrain import cog, read_grid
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
    raw = read_grid(pack / "ground.tif")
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


def apply_grades(gx, gz, y, grades):
    if not grades:
        return y
    y = np.array(y, dtype=np.float64, copy=True)
    for spec in grades:
        shoulder = float(spec["shoulder"])
        edges = np.asarray(spec["edges"], dtype=np.float64)
        if not len(edges) or shoulder <= 0:
            continue
        ax, az, bx, bz, ha, hb = edges.T
        min_x = min(ax.min(), bx.min()) - shoulder
        max_x = max(ax.max(), bx.max()) + shoulder
        min_z = min(az.min(), bz.min()) - shoulder
        max_z = max(az.max(), bz.max()) + shoulder
        near = (gx >= min_x) & (gx <= max_x) & (gz >= min_z) & (gz <= max_z)
        if not np.any(near):
            continue
        idx_near = np.flatnonzero(near)
        px = gx[idx_near, None]
        pz = gz[idx_near, None]
        abx = bx - ax
        abz = bz - az
        ab2 = np.maximum(abx * abx + abz * abz, 1e-8)
        t = np.clip(((px - ax) * abx + (pz - az) * abz) / ab2, 0.0, 1.0)
        qx = ax + abx * t
        qz = az + abz * t
        d2 = (px - qx) ** 2 + (pz - qz) ** 2
        best = np.argmin(d2, axis=1)
        rows = np.arange(len(idx_near))
        dist = np.sqrt(d2[rows, best])
        hit = dist < shoulder
        if not np.any(hit):
            continue
        target = ha[best[hit]] + (hb[best[hit]] - ha[best[hit]]) * t[rows[hit], best[hit]]
        u = np.clip(dist[hit] / shoulder, 0.0, 1.0)
        w = u * u * (3.0 - 2.0 * u)
        sel = idx_near[hit]
        y[sel] = target + (y[sel] - target) * w
    return y


def in_grade_bounds(gx, gz, grades, pad=0.0):
    mask = np.zeros(len(gx), dtype=bool)
    for spec in grades:
        shoulder = float(spec["shoulder"])
        edges = np.asarray(spec["edges"], dtype=np.float64)
        if not len(edges) or shoulder <= 0:
            continue
        ax, az, bx, bz, _, _ = edges.T
        reach = shoulder + pad
        mask |= (
            (gx >= min(ax.min(), bx.min()) - reach)
            & (gx <= max(ax.max(), bx.max()) + reach)
            & (gz >= min(az.min(), bz.min()) - reach)
            & (gz <= max(az.max(), bz.max()) + reach)
        )
    return mask


def terrain(heights, boundary, grade_offset=None, grades=None):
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
    if grades and grade_offset is not None:
        ox, oz = grade_offset
        tri_xy = flat[indices.reshape(-1, 3)]
        cx = tri_xy[:, :, 0].mean(axis=1) + ox
        cz = tri_xy[:, :, 1].mean(axis=1) + oz
        # Refine triangles covering the graded shoulder (padded beyond the blend zone
        # so boundary midpoints sit on ungraded linear faces with zero seam crack).
        refine = in_grade_bounds(cx, cz, grades, pad=1.5)
        if np.any(refine):
            sub = tri_xy[refine]
            a, b, c = sub[:, 0], sub[:, 1], sub[:, 2]
            ab, bc, ca = (a + b) * 0.5, (b + c) * 0.5, (c + a) * 0.5
            split = np.concatenate(
                [
                    np.stack([a, ab, ca], axis=1),
                    np.stack([ab, b, bc], axis=1),
                    np.stack([ca, bc, c], axis=1),
                    np.stack([ab, bc, ca], axis=1),
                ]
            )
            all_tris = np.concatenate([tri_xy[~refine], split])
            flat, indices = np.unique(
                all_tris.reshape(-1, 2), axis=0, return_inverse=True
            )
    y = interpolate(heights, *flat.T)
    if grades and grade_offset is not None:
        ox, oz = grade_offset
        y = apply_grades(flat[:, 0] + ox, flat[:, 1] + oz, y, grades)
    mesh = tm.Trimesh(
        np.column_stack((flat[:, 0], y, flat[:, 1])),
        indices.reshape(-1, 3),
        process=False,
    )
    assert np.all(mesh.face_normals[:, 1] >= 0)
    return mesh


def write_vectors(folder, layers, snapshot, stem="park"):
    (folder / f"{stem}.gpkg").unlink(missing_ok=True)
    for name, (kind, features) in layers.items():
        collection = []
        schema = {
            "geometry": kind,
            "properties": {"asset_id": "str", "game_y_m": "float"},
        }
        with (
            fiona.Env(OGR_CURRENT_DATE=snapshot),
            fiona.open(
                folder / f"{stem}.gpkg",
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


def scenery(heights, boundary, x, z, pack, model):
    data, groups = objects.collect(pack, model)

    def ring(points):
        return sh.Polygon(np.asarray(points) - [x, z]).buffer(0)

    grades = data.get("grades", [])
    cuts = sh.union_all([ring(outline) for outline, _ in data["cuts"]])
    # Extend the render surface to the painted islands and sign beside the parcel.
    islands = sh.union_all(
        [
            ring(outline)
            for name, _, outline, *_ in data["surfaces"]
            if name in ("pavement-art", "east-paths")
        ]
        + [
            ring(quad["outline"])
            for spec in grades
            for quad in spec.get("quads", [])
        ]
    ).convex_hull
    apron = islands.buffer(3, quad_segs=3)
    if model == "park":
        boundary = boundary.union(ring(data["lawn"])).union(apron)
    ground = boundary.difference(cuts)
    layers = defaultdict(list)
    for name, rgb, outline, layer, recipe, tint in data["surfaces"]:
        layers[name, rgb, layer, recipe, tuple(tint)].append(ring(outline))
    seen = {}
    areas = {}
    previous = None
    other = None
    for key in sorted(layers, key=lambda k: (k[2], k[0], k[1]), reverse=True):
        name, rgb, layer, *_ = key
        area = polygonal(sh.union_all(layers[key]).difference(cuts))
        if area.is_empty:
            continue
        prior = seen.get(layer)
        # Strips turning a corner can overlap within one material. Trim the joint
        # but still reject unexpected overlap with different park surfaces.
        if previous != key[:3]:
            previous = key[:3]
            other = prior
        if prior is not None and sh.intersects(area, prior):
            overlap = area.intersection(other).area if other is not None else 0
            assert model != "park" or overlap <= 1e-3, (
                f"same-layer surface overlap on layer {layer} for {name}: {overlap:.6f} m^2"
            )
            area = polygonal(area.difference(prior))
            if area.is_empty:
                continue
        seen[layer] = area if prior is None else prior.union(area)
        areas[key] = area
    for key in layers:
        name, rgb, layer, recipe, tint = key
        area = areas.get(key)
        if area is None:
            continue
        path = terrain(heights, area, grade_offset=(x, z), grades=grades)
        path.apply_translation([x, layer * 0.009, z])
        path.visual.vertex_colors = np.array([*objects.colour(rgb), 1.0])
        path.metadata.update(
            recipe=recipe, tint=np.broadcast_to(tint, (len(path.vertices), 4))
        )
        groups[name].append(path)
    return terrain(heights, ground, grade_offset=(x, z), grades=grades), groups, data


def build(pack, meta, game, gis):
    x, z, heights, transform = grid(pack, meta)
    model_id = meta.get("model", "park")
    source = json.loads((pack / "parcel.geojson").read_text())
    if model_id == "park":
        features = [(meta["id"], shape(source))]
    else:
        features = [(f["id"], shape(f["geometry"])) for f in source["features"]]
        assert [k for k, _ in features] == meta["parcel_ids"]
    ll = sh.union_all([g for _, g in features])
    project = Transformer.from_crs(4326, 2240, always_xy=True).transform
    parcels = [(k, project_geometry(g, project), None) for k, g in features]
    parcel = sh.union_all([g for _, g, _ in parcels])
    pixel = transform * Affine.translation(x, z)
    boundary = project_geometry(parcel, lambda e, n: (~pixel) * (e, n))
    mesh = terrain(heights, boundary)
    rows, cols = np.indices(heights.shape)
    mask = sh.intersects_xy(boundary, cols, rows)
    raster = np.where(mask, heights, -9999).astype("float32")
    cog(gis / "game-height.tif", raster, pixel, crs="EPSG:2240",
        nodata=-9999, GAME_COMMIT=meta["game_commit"])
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
    render, groups, data = scenery(heights, boundary, x, z, pack, model_id)
    crossings = []
    footprints = []
    if model_id == "park":
        ends = np.array(meta["bridge_game_xz"])
        center = ends.mean(axis=0)
        deck = float(interpolate(heights, *(center - [x, z])))
        crossing = sh.LineString([transform * tuple(p) for p in ends])
        assert parcel.contains(crossing)
        crossings.append(("bridge-01", crossing, deck))
        buildings = [
            (
                "stone-house",
                project_geometry(
                    sh.box(*data["house"]), lambda u, v: transform * (u, v)
                ),
                None,
            )
        ]
    else:
        buildings = []
        for i, (outline, top) in enumerate(data["tops"]):
            part = sh.Polygon([transform * tuple(p) for p in outline])
            buildings.append((f"{model_id}-roof-{i + 1:02}", part, top))
        for i, outline in enumerate(
            sh.get_parts(sh.union_all([g for _, g, _ in buildings]))
        ):
            assert parcel.intersects(outline)
            footprints.append(
                (f"{model_id}-footprint-{i + 1:02}", sh.MultiPolygon([outline]), None)
            )
    origin = meta["origin_game_xz"]
    mesh.apply_translation([x - origin[0], 0, z - origin[1]])
    # Export a loose copy for tools that need a separate texture.
    texture = np.random.default_rng(73).integers(-13, 14, (256, 256, 1))
    image = Image.fromarray((texture + [112, 137, 79]).astype("uint8"))
    if model_id == "park":
        image = Image.open(materials.ROOT / "grass.jpg")
        materials.save_grass(image, game / "grass.png")
    else:
        image.save(game / "grass.png")
    mesh.visual = tm.visual.TextureVisuals(
        uv=mesh.vertices[:, [0, 2]] / 2,
        material=tm.visual.material.PBRMaterial(
            baseColorTexture=image, metallicFactor=0, roughnessFactor=1
        ),
    )
    if model_id == "park":
        materials.grass(mesh, origin)
        materials.write(mesh, game / "terrain.glb")
    else:
        mesh.export(game / "terrain.glb")
    shared.externalize(game / "terrain.glb")
    render.apply_translation([x - origin[0], 0, z - origin[1]])
    render.visual = tm.visual.TextureVisuals(
        uv=render.vertices[:, [0, 2]] / 2, material=mesh.visual.material
    )
    if model_id == "park":
        materials.grass(render, origin)
    scene = tm.Scene()
    scene.add_geometry(render, node_name="terrain", geom_name="terrain")
    anchors = []
    placements = {}
    interiors = {}
    pivots = {}
    for name, parts in sorted(groups.items()):
        model = tm.util.concatenate(parts)
        pivot = model.bounds.mean(axis=0)
        pivot[1] = model.bounds[0, 1]
        # Adjacent yard and drive edges need the same float32 rounding in GLB.
        if model_id == "usps" and name.endswith("-paths"):
            pivot[[0, 2]] = origin
        # The shell sorts before its optional interior. Both assets use the
        # shell's coordinate frame, independent of the extent of furnishings.
        if name.endswith("-interior"):
            exterior = name.removesuffix("-interior")
            pivot = pivots[exterior].copy()
            interiors[name] = exterior
        pivots[name] = pivot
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
            model = tm.util.concatenate(
                [p for p in parts if not p.metadata.get("water")]
            )
            water = tm.util.concatenate(wet).apply_transform(inverse)
            child = dict(
                node_name=name + ".water",
                geom_name=name + ".water",
                parent_node_name=name,
            )
        if model_id == "park":
            materials.tag(
                model, [part for part in parts if not part.metadata.get("water")]
            )
            if wet:
                materials.tag(water, wet)
        model.apply_transform(inverse)
        if wet:
            standalone = tm.Scene()
            standalone.add_geometry(model, node_name=name, geom_name=name)
            standalone.add_geometry(water, **child)
            materials.write(standalone, game / f"{name}.glb")
        else:
            if model_id == "park":
                materials.write(model, game / f"{name}.glb")
            else:
                model.export(game / f"{name}.glb")
        anchors.append(
            (name, sh.Point(transform * (pivot[0], pivot[2])), float(pivot[1]))
        )
        placement[:3, 3] -= [origin[0], 0, origin[1]]
        placements[name] = placement.tolist()
        if name in interiors:
            continue
        scene.add_geometry(model, node_name=name, geom_name=name, transform=placement)
        if wet:
            scene.add_geometry(water, **child)
    write_vectors(
        gis,
        {
            "parcel": ("MultiPolygon", parcels),
            "objects": ("Point", anchors),
            "modeled-buildings": ("Polygon", buildings),
            "footprints": ("MultiPolygon", footprints),
            "contours": ("MultiLineString", contours),
            "crossings": ("LineString", crossings),
        },
        meta["snapshot_utc"],
        "park" if model_id == "park" else "site",
    )
    # The fitted ground includes cutouts. Keep the separate uncut topo for GIS.
    if model_id == "park":
        materials.write(render, game / "terrain-surface.glb")
    else:
        render.export(game / "terrain-surface.glb")
    placement_data = {
        **placements,
        "game_xz_origin": origin,
        "scene_xz_to_epsg2240": list(transform * Affine.translation(*origin))[:6],
        "units": "metres",
        "height_reference": meta["height_reference"],
    }
    (game / "placement.json").write_text(json.dumps(placement_data, indent=2) + "\n")
    nodes = [{"id": "scene", "kind": "scene", "asset": "scene.json"}]
    for name in sorted(scene.graph.nodes_geometry):
        parent = scene.graph.transforms.parents[name]
        child = parent != scene.graph.base_frame
        position = scene.graph[name][0][:3, 3]
        nodes.append(
            {
                "id": name,
                "kind": (
                    "water"
                    if child
                    else (name.rsplit("-", 1)[0] if name[-1].isdigit() else name)
                ),
                "parent": parent if child else "scene",
                "asset": (parent if child else name) + ".glb",
                "xyz_m": [round(float(v), 4) for v in position],
            }
        )
    for name, exterior in interiors.items():
        assert placements[name] == placements[exterior]
        nodes.append(
            {
                "id": name,
                "kind": "interior",
                "parent": exterior,
                "asset": name + ".glb",
                "optional": True,
                "xyz_m": [round(row[3], 4) for row in placements[name][:3]],
            }
        )
    index = {"schema": 1, "parcel": meta, "bounds": ll.bounds, "nodes": nodes}
    instances = data["shared_models"]
    if instances:
        catalog = json.loads(
            (Path(__file__).resolve().parents[1] / "shared/catalog.json").read_text()
        )
        missing = instances.keys() - {node["id"] for node in nodes}
        if missing:
            raise ValueError(f"Shared models without scene nodes: {sorted(missing)}")
        index["shared_models"] = {
            key: catalog[key] for key in sorted(set(instances.values()))
        }
        for node in nodes:
            if node["id"] in instances:
                node["model"] = instances[node["id"]]
    (game / "parcel-index.json").write_text(json.dumps(index, indent=2) + "\n")
    members = []
    for node in nodes:
        if node.get("parent") != "scene" or node.get("optional"):
            continue
        name = node["id"]
        asset = "terrain-surface" if name == "terrain" else name
        members.append(
            dict(
                parcel=meta["id"],
                asset=shared.externalize(game / f"{asset}.glb"),
                node=name,
                matrix=scene.graph[name][0].tolist(),
                children=[
                    n["id"]
                    for n in nodes
                    if n.get("parent") == name and not n.get("optional")
                ],
            )
        )
    group = dict(
        schema="mft-group/1",
        kind="parcel",
        parcel=meta["id"],
        game_xz_origin=origin,
        members=members,
    )
    (game / "scene.json").write_text(json.dumps(group, indent=2) + "\n")
    return ll.bounds
