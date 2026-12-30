"""Render the actual exported geometry to transparent isometric WebP thumbnails."""

import argparse
import hashlib
import json
import math
import subprocess
import sys
from pathlib import Path
from zipfile import ZipFile

import numpy as np
import trimesh
import shapely as sh
from pyproj import Transformer
from tiles import build_tiles, digest
from vulkan_renderer import frame_image, renderer

root = Path(__file__).resolve().parent
out = root / "public/thumbs"
out.mkdir(parents=True, exist_ok=True)
# View from above with world Y up.
camera = trimesh.transformations.euler_matrix(-0.60, -0.85, 0, "sxyz")[:3, :3]
light = np.array([-0.4, 0.8, 0.45])
# Match the native viewer's solid palette at thumbnail scale.
recipes = json.loads((root.parent / "surfaces/recipes.json").read_text())
release = root / "release"
sites = json.loads((release / "catalog.json").read_text())["parcels"]


QUALITY = 92
RENDER_KEY = digest(["rgba-lanczos3-v1", light.tolist(), recipes, QUALITY,
                     (root.parent / "tools/renderer/src/shader.wgsl").read_text()])


def asset_key(asset):
    """Staging verifies catalog hashes, including shared meshes and textures."""
    return [asset["sha256"], [
        asset_key(sites[dep["parcel"]]["assets"][dep["asset"]])
        for dep in asset.get("dependencies", [])
    ]]


def file_key(path):
    if path.is_file():
        with path.open("rb") as stream:
            return hashlib.file_digest(stream, "sha256").hexdigest()


def write_json(path, value):
    temp = path.with_suffix(".tmp")
    temp.write_text(json.dumps(value))
    temp.replace(path)


# Road and junction packages use the same game coordinate system as parcels.
# Read the staged download archives so both map modes reflect the release.
def map_sources():
    sources = {
        ident: (site, release / site["assets"]["scene"]["url"].split("/")[-1], False,
                scene_fingerprint(site))
        for ident, site in sites.items() if "scene" in site["assets"]
    }
    entries = {}
    for index in sorted(release.glob("roads-*.json")):
        catalog = json.loads(index.read_text())
        if catalog.get("schema") != "mft-streets/1":
            continue
        for entry in catalog["assets"]:
            if entry["id"] in entries and entries[entry["id"]] != entry:
                raise ValueError(f"Conflicting street packages: {entry['id']}")
            entries[entry["id"]] = entry
    cache = root.parent / "target/map-street-packs"
    for entry in entries.values():
        ident = entry["id"]
        archive = release / entry["file"]
        if hashlib.sha256(archive.read_bytes()).hexdigest() != entry["sha256"]:
            raise ValueError(f"Invalid street archive: {archive}")
        key = ident.split("/")[-1]
        directory = cache / archive.stem / entry["sha256"]
        scene = directory / "scene.json"
        names = ("manifest.json", "scene.json", archive.stem + ".glb")
        if not all((directory / name).is_file() for name in names):
            directory.mkdir(parents=True, exist_ok=True)
            with ZipFile(archive) as pack:
                for name in names:
                    (directory / name).write_bytes(pack.read(f"{key}/{name}"))
        site = json.loads((directory / "manifest.json").read_text())
        if site["id"] != ident or site["kind"] not in ("road", "intersection"):
            raise ValueError(f"Invalid street manifest: {ident}")
        site.update(file_prefix=archive.stem + "-", download=entry["file"])
        sources[ident] = (site, scene, True, digest([RENDER_KEY, entry["sha256"]]))
    return sources


def geometry(path, transform, name=None, local=False, skip_names=()):
    if path.suffix == ".glb":
        model = trimesh.load_scene(path, process=False)
        for node in model.graph.nodes_geometry:
            matrix, key = model.graph[node]
            yield transform @ matrix, model.geometry[key], name or node
        return
    group = json.loads(path.read_text())
    for member in group["members"]:
        if member["node"] in skip_names:
            continue
        if local:
            member_path = path.parent / (member["asset"] + ".glb")
        else:
            asset = sites[member["parcel"]]["assets"][member["asset"]]
            member_path = release / asset["url"].split("/")[-1]
        yield from geometry(member_path, transform @ member["matrix"], member["node"], local, skip_names)


def scene_geometry(path, local=False):
    positions, colors = [], []
    bounds = []
    for matrix, mesh, _ in geometry(path, np.eye(4), local=local):
        vertices = trimesh.transform_points(mesh.vertices, matrix)
        bounds.extend([vertices.min(0), vertices.max(0)])
        positions.append(vertices[mesh.faces].reshape(-1, 3))
        visual = mesh.visual
        if visual.kind == "vertex":
            rgb = visual.vertex_colors[:, :3] / 255
        else:
            tint = visual.vertex_attributes.get("color")
            rgb = (
                (tint[:, :3] / (255 if tint.dtype.kind == "u" else 1))
                if tint is not None
                else np.ones_like(vertices)
            )
            image = visual.material.baseColorTexture
            if visual.material.name in recipes and image is not None:
                rgb = (
                    rgb
                    * (np.array(recipes[visual.material.name]["solid_srgb"]) / 255)
                    ** 2.2
                )
            elif image is not None:
                tile = np.asarray(image.convert("RGB"))
                u, v = ((visual.uv % 1) * image.size).astype(int).T
                rgb = rgb * (tile[-1 - v, u] / 255) ** 2.2
        shade = 0.53 + 0.65 * np.maximum(
            0, mesh.face_normals @ matrix[:3, :3].T @ light
        )
        colors.append((rgb[mesh.faces] * shade[:, None, None]).reshape(-1, 3))
    return np.concatenate(positions), np.concatenate(colors), bounds


def render(xyz, colors, width, height):
    dimensions = (width * 2, height * 2)
    vertices = np.column_stack((xyz, colors)).astype("f4")
    device = renderer()
    device.upload(0, vertices)
    try:
        pixels = device.draw(dimensions, [0])
    finally:
        device.drop(0)
    return frame_image(pixels, dimensions, (width, height))


def projection(site, local=False):
    """Return a function mapping scene X/Z coordinates to WGS84."""
    placement_path = release / (site["file_prefix"] + "placement.json")
    if local or not placement_path.exists():
        ox, oz = site["origin_game_xz"]
        east = 111320 * math.cos(math.radians(32.8372))
        def project(x, z):
            a, b = x + ox - 3.1, -(z + oz + 3.1)
            return (
                -83.62823370 + (a * 0.81423298 + b * 0.58053824) / east,
                32.83779450 + (-a * 0.58053824 + b * 0.81423298) / 110900,
            )
        return project
    placement = json.loads(placement_path.read_text())
    a, b, c, d, e, f = placement["scene_xz_to_epsg2240"]
    to_wgs = Transformer.from_crs(2240, 4326, always_xy=True)
    return lambda x, z: to_wgs.transform(a*x+b*z+c, d*x+e*z+f)


def street_geometry(site, path, local=False, existing=()):
    """Extract mapped surfaces from the exported scene, preserving actual outlines."""
    prefix = site["file_prefix"]
    project = projection(site, local)
    features = list(existing)
    skip_names = {feature["properties"]["asset_id"] for feature in existing}
    if existing:
        # Keep already projected parcel surfaces when upgrading a cached map.
        skip_names.update(("exterior", "grounds"))
    for matrix, mesh, name in geometry(path, np.eye(4), local=local, skip_names=skip_names):
        if site.get("kind") in ("road", "intersection"):
            kind = "road"
        elif name == "exterior":
            kind = "building"
        elif name in ("grounds", "terrain"):
            kind = "ground"
        elif any(word in name for word in ("paths", "pavement", "stairs", "steps", "drive", "parking", "crossing")):
            kind = "path"
        elif any(word in name for word in ("pool", "stream", "fountain", "waterfall")):
            kind = "water"
        elif any(word in name for word in ("tree", "palm", "sapling", "shrub", "hedge", "planting-bed", "lilies")):
            kind = "vegetation"
        else:
            kind = "object"
        vertices = trimesh.transform_points(mesh.vertices, matrix)
        triangles = vertices[mesh.faces][:, :, [0, 2]]
        polygons = sh.polygons(triangles)
        valid = sh.area(polygons) > 0.0001
        if not valid.any():
            continue
        area = sh.union_all(polygons[valid]).simplify(0.20, preserve_topology=True)
        if area.is_empty:
            continue
        mapped = sh.transform(area, project, interleaved=False)
        # Reprojection can collapse tiny edges or introduce self-intersections
        # at geographic precision. Repair polygon topology before snapping.
        if not sh.is_valid(mapped):
            mapped = sh.buffer(sh.make_valid(mapped), 0)
        mapped = sh.set_precision(mapped, 0.0000001)
        if mapped.is_empty:
            continue
        features.append({
            "type": "Feature",
            "properties": {"asset_id": name, "kind": kind},
            "geometry": sh.geometry.mapping(mapped),
        })
    filename = prefix + "street.geojson"
    (satellite_dir / filename).write_text(json.dumps({"type": "FeatureCollection", "features": features}))
    return "/satellite/" + filename, features


def covered_county_ids(site, features):
    """Identify spatially associated county polygons touched by actual model surfaces."""
    source = root.parent / "parcels" / site["id"] / "parcel.geojson"
    if not source.is_file():
        return []
    data = json.loads(source.read_text())
    if not features:
        return []
    boundaries = data["features"] if data["type"] == "FeatureCollection" else [
        {"geometry": data, "properties": {"parcel_no": site["id"].split("/")[-1]}}
    ]
    coverage = sh.union_all([sh.geometry.shape(f["geometry"]) for f in features])
    to_m = Transformer.from_crs(4326, 3857, always_xy=True)
    coverage = sh.transform(coverage, to_m.transform, interleaved=False)
    covered = []
    for feature in boundaries:
        polygon = sh.transform(sh.geometry.shape(feature["geometry"]), to_m.transform, interleaved=False)
        if not sh.is_valid(polygon):
            polygon = sh.make_valid(polygon)
        if coverage.intersection(polygon).area > 1:
            covered.append(str(feature["properties"]["parcel_no"]).replace("-", ""))
    return sorted(set(covered))


def geo_transform(site, local=False):
    """A local WGS84 affine, suitable for precise client-side mesh projection."""
    project = projection(site, local)
    lon, lat = project(0, 0)
    lon_x, lat_x = project(1, 0)
    lon_z, lat_z = project(0, 1)
    return [lon_x - lon, lon_z - lon, lon, lat_x - lat, lat_z - lat, lat]


def map_preview(site, path, xyz, colors, local=False):
    image = satellite(site, xyz, colors, local=local)
    street, features = street_geometry(site, path, local=local)
    image["street"] = street
    image["street_features"] = len(features)
    image["covered_county_ids"] = covered_county_ids(site, features)
    image["coverage_verified"] = True
    image["geo_transform"] = geo_transform(site, local)
    image["vector_version"] = 2
    if site.get("kind") in ("road", "intersection"):
        image.update(kind=site["kind"], title=site["name"], download=site["download"])
    return image


def satellite(site, xyz, colors, local=False):
    """Project scene vertices into Web Mercator before orthographic rasterization."""
    prefix = site["file_prefix"]
    x, y, z = xyz.T
    lon, lat = projection(site, local)(x, z)
    to_map = Transformer.from_crs(4326, 3857, always_xy=True)
    east, north = to_map.transform(lon, lat)
    projected = np.column_stack((east, north, -y))
    lo, hi = projected.min(0), projected.max(0)
    # Expand by a small margin so antialiasing never clips edge geometry.
    lo[:2] -= 0.25
    hi[:2] += 0.25
    span = hi - lo
    dimensions = np.maximum(1, np.ceil(span[:2] * min(8, 2048 / max(span[:2])))).astype(int)
    clip = (projected - (lo + hi) / 2) * 2 / np.maximum(span, 0.001)
    clip[:, 2] *= 0.95
    filename = prefix + "satellite.webp"
    image = render(clip, colors, *dimensions)
    image.save(satellite_dir / filename, quality=QUALITY)
    to_wgs = Transformer.from_crs(3857, 4326, always_xy=True)
    west, south = to_wgs.transform(*lo[:2])
    east, north = to_wgs.transform(*hi[:2])
    return {"image": "/satellite/" + filename, "bounds": [[south, west], [north, east]]}


satellite_dir = root / "public/satellite"
satellite_dir.mkdir(parents=True, exist_ok=True)


def release_previews():
    cache = root.parent / "target/thumbnail-cache.json"
    cache.parent.mkdir(parents=True, exist_ok=True)
    old = json.loads(cache.read_text()) if cache.is_file() else {}
    records = {}
    index = satellite_dir / "index.json"
    satellites = json.loads(index.read_text()) if index.is_file() else {}
    assets = {asset["url"].split("/")[-1]: asset
              for site in sites.values() for asset in site["assets"].values()}
    scene_sites = {
        site["assets"]["scene"]["url"].split("/")[-1]: site
        for site in sites.values() if "scene" in site["assets"]
    }
    sizes = {}
    for path in (
        sorted(p for p in release.glob("*.glb") if not p.stem.endswith("-shared"))
        + sorted(release.glob("*scene.json"))
        + ([release / "intersection.json"] if (release / "intersection.json").exists() else [])
    ):
        size = 384
        if path.stem.endswith("scene"):
            size = 640 if sites[json.loads(path.read_text())["parcel"]].get("module") else 1440
        elif path.stem == "intersection":
            size = 1440
        target = out / (path.stem + ".webp")
        asset = assets.get(path.name)
        key = digest([RENDER_KEY, camera.tolist(), size, file_key(path),
                      asset_key(asset) if asset else None])
        record = old.get(path.name, {})
        if (record.get("key") == key and len(record.get("bounds", [])) == 3
                and target.is_file() and record.get("bytes") == target.stat().st_size
                and record.get("sha256") == file_key(target)):
            records[path.name] = record
            sizes[path.stem] = record["bounds"]
            continue
        xyz, colors, bounds = scene_geometry(path)
        if path.name in scene_sites:
            site = scene_sites[path.name]
            fingerprint = scene_fingerprint(site)
            if satellites.get(site["id"], {}).get("fingerprint") != fingerprint:
                satellites[site["id"]] = map_preview(site, path, xyz, colors)
                satellites[site["id"]]["fingerprint"] = fingerprint
        sizes[path.stem] = np.ptp(bounds, axis=0).round(2).tolist()
        xyz = xyz @ camera
        xyz -= (xyz.max(0) + xyz.min(0)) / 2
        xyz /= max(np.abs(xyz[:, :2]).max(), 0.001) * 1.10
        xyz[:, 2] *= -0.95 / max(abs(xyz[:, 2]).max(), 1)
        temporary = target.with_suffix(".tmp")
        render(xyz, colors, size, size).save(temporary, format="WEBP", quality=QUALITY)
        temporary.replace(target)
        records[path.name] = {"key": key, "bounds": sizes[path.stem],
                              "bytes": target.stat().st_size, "sha256": file_key(target)}
    write_json(out / "sizes.json", sizes)
    write_json(cache, records)
    release_map_previews(index=satellites)


def local_previews(directory):
    """Render already-exported local parcel scenes for the development map."""
    published = json.loads((satellite_dir / "index.json").read_text())
    local_index = {}
    for scene in sorted(directory.glob("*/scene.json")):
        manifest = json.loads((scene.parent / "manifest.json").read_text())
        ident = manifest["id"]
        if ident in published:
            continue
        # Only use models that belong to this checkout's parcel catalog.
        pack = root.parent / "parcels" / ident
        if not (pack / "parcel-index.json").is_file():
            continue
        site = {**manifest, "file_prefix": "local-" + scene.parent.name + "-"}
        xyz, colors, _ = scene_geometry(scene, local=True)
        local_index[ident] = map_preview(site, scene, xyz, colors, local=True)
        expected = json.loads((scene.parent / "parcel-index.json").read_text())["bounds"]
        (south, west), (north, east) = local_index[ident]["bounds"]
        if not (expected[0] < east and west < expected[2]
                and expected[1] < north and south < expected[3]):
            raise ValueError(f"Local render does not intersect parcel extent: {ident}")
        print("Rendered", ident, flush=True)
    (satellite_dir / "local-index.json").write_text(json.dumps(local_index))


def scene_fingerprint(site):
    directory = root.parent / "parcels" / site["id"]
    return digest([RENDER_KEY, "projection-v3", asset_key(site["assets"]["scene"]),
                   site.get("origin_game_xz"), site.get("site_boundary"),
                   file_key(release / (site["file_prefix"] + "placement.json")),
                   file_key(directory / "parcel.geojson"),
                   file_key(directory / "site-boundary.geojson")])


def release_map_previews(first=None, index=None):
    """Generate map assets, publishing the complete index atomically."""
    index_path = satellite_dir / "index.json"
    if index is None:
        index = json.loads(index_path.read_text()) if index_path.exists() else {}
    sources = map_sources()
    index = {ident: entry for ident, entry in index.items() if ident in sources}

    for ident in sorted(sources, key=lambda ident: (ident != first, not sources[ident][2], ident)):
        site, path, local, fingerprint = sources[ident]
        old = index.get(ident, {})
        if old.get("fingerprint") == fingerprint and all(
            (root / "public" / old[key].lstrip("/")).is_file() for key in ("image", "street")
        ):
            if old.get("vector_version") != 2:
                existing = json.loads((root / "public" / old["street"].lstrip("/")).read_text())["features"]
                old["street"], features = street_geometry(site, path, local=local, existing=existing)
                old["street_features"] = len(features)
                if len(features) != len(existing) or not old.get("coverage_verified"):
                    old["covered_county_ids"] = covered_county_ids(site, features)
                old["vector_version"] = 2
                old["coverage_verified"] = True
                if local:
                    old.update(kind=site["kind"], title=site["name"], download=site["download"])
            if not old.get("coverage_verified"):
                street = json.loads((root / "public" / old["street"].lstrip("/")).read_text())
                old["covered_county_ids"] = covered_county_ids(site, street["features"])
                old["coverage_verified"] = True
            if "geo_transform" not in old:
                old["geo_transform"] = geo_transform(site)
            continue
        xyz, colors, _ = scene_geometry(path, local=local)
        image = map_preview(site, path, xyz, colors, local=local)
        image["fingerprint"] = fingerprint
        index[ident] = image
        print("Rendered", ident, flush=True)
    write_json(index_path, index)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--local-dir", type=Path, help="render additional already-exported parcel scenes for dev")
    parser.add_argument("--map-only", action="store_true", help="render map imagery for the complete staged release")
    parser.add_argument("--first", help="render this parcel ID first in map-only mode")
    args = parser.parse_args()
    if args.local_dir:
        local_previews(args.local_dir)
        additional = json.loads((satellite_dir / "local-index.json").read_text())
        if additional:
            build_tiles(local=True)
    elif args.map_only:
        release_map_previews(args.first)
        subprocess.run([sys.executable, str(root / "xyz_tiles.py")], check=True)
    else:
        release_previews()
        subprocess.run([sys.executable, str(root / "xyz_tiles.py")], check=True)
