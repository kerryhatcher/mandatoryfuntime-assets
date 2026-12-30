"""Render the actual exported geometry to transparent isometric WebP thumbnails."""

import json
from pathlib import Path

import moderngl as gl
import numpy as np
import trimesh
import shapely as sh
from PIL import Image
from pyproj import Transformer

root = Path(__file__).resolve().parent
out = root / "public/thumbs"
out.mkdir(parents=True, exist_ok=True)
ctx = gl.create_context(standalone=True, backend="egl")
ctx.enable(gl.DEPTH_TEST)
program = ctx.program(
    vertex_shader="""#version 330
in vec3 position;
in vec3 rgb;
out vec3 color;
void main(){gl_Position=vec4(position,1); color=rgb;}
""",
    fragment_shader="""#version 330
in vec3 color;
out vec4 pixel;
void main(){
    pixel=vec4(pow(color, vec3(0.4545)),1.);
}
""",
)
# View from above with world Y up.
camera = trimesh.transformations.euler_matrix(-0.60, -0.85, 0, "sxyz")[:3, :3]
light = np.array([-0.4, 0.8, 0.45])
# Match the native viewer's solid palette at thumbnail scale.
recipes = json.loads((root.parent / "surfaces/recipes.json").read_text())
release = root / "release"
sites = json.loads((release / "catalog.json").read_text())["parcels"]


def geometry(path, transform, name=None):
    if path.suffix == ".glb":
        model = trimesh.load_scene(path, process=False)
        for node in model.graph.nodes_geometry:
            matrix, key = model.graph[node]
            yield transform @ matrix, model.geometry[key], name or node
        return
    group = json.loads(path.read_text())
    for member in group["members"]:
        asset = sites[member["parcel"]]["assets"][member["asset"]]
        yield from geometry(
            release / asset["url"].split("/")[-1], transform @ member["matrix"], member["node"]
        )


def scene_geometry(path):
    positions, colors = [], []
    bounds = []
    for matrix, mesh, _ in geometry(path, np.eye(4)):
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
    fb = ctx.simple_framebuffer((width * 2, height * 2), components=4)
    fb.use()
    fb.clear()
    buffer = ctx.buffer(np.column_stack((xyz, colors)).astype("f4"))
    vao = ctx.simple_vertex_array(program, buffer, "position", "rgb")
    vao.render()
    img = Image.frombytes("RGBA", fb.size, fb.read(components=4)).transpose(
        Image.Transpose.FLIP_TOP_BOTTOM
    )
    for resource in [vao, buffer, fb]:
        resource.release()
    return img.resize((width, height), Image.Resampling.LANCZOS)


def street_geometry(site, path):
    """Extract mapped surfaces from the exported scene, preserving actual outlines."""
    prefix = site["file_prefix"]
    placement = json.loads((release / (prefix + "placement.json")).read_text())
    a, b, c, d, e, f = placement["scene_xz_to_epsg2240"]
    to_wgs = Transformer.from_crs(2240, 4326, always_xy=True)
    features = []
    for matrix, mesh, name in geometry(path, np.eye(4)):
        if any(word in name for word in ("paths", "pavement", "stairs", "drive", "parking", "crossing")):
            kind = "path"
        elif any(word in name for word in ("pool", "stream", "fountain", "waterfall")):
            kind = "water"
        elif any(word in name for word in ("tree", "palm", "sapling", "shrub", "hedge", "planting-bed")):
            kind = "vegetation"
        else:
            continue
        vertices = trimesh.transform_points(mesh.vertices, matrix)
        triangles = vertices[mesh.faces][:, :, [0, 2]]
        polygons = sh.polygons(triangles)
        valid = sh.area(polygons) > 0.0001
        if not valid.any():
            continue
        area = sh.union_all(polygons[valid]).simplify(0.20, preserve_topology=True)
        if area.is_empty:
            continue
        mapped = sh.transform(area, lambda x, z: to_wgs.transform(a*x+b*z+c, d*x+e*z+f), interleaved=False)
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
    return "/satellite/" + filename


def satellite(site, xyz, colors):
    """Project scene vertices into Web Mercator before orthographic rasterization."""
    prefix = site["file_prefix"]
    placement = json.loads((release / (prefix + "placement.json")).read_text())
    a, b, c, d, e, f = placement["scene_xz_to_epsg2240"]
    x, y, z = xyz.T
    to_map = Transformer.from_crs(2240, 3857, always_xy=True)
    east, north = to_map.transform(a * x + b * z + c, d * x + e * z + f)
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
    image.save(satellite_dir / filename, quality=92)
    to_wgs = Transformer.from_crs(3857, 4326, always_xy=True)
    west, south = to_wgs.transform(*lo[:2])
    east, north = to_wgs.transform(*hi[:2])
    return {"image": "/satellite/" + filename, "bounds": [[south, west], [north, east]]}


satellite_dir = root / "public/satellite"
satellite_dir.mkdir(parents=True, exist_ok=True)
satellites = {}
scene_sites = {
    site["assets"]["scene"]["url"].split("/")[-1]: site
    for site in sites.values() if "scene" in site["assets"]
}
sizes = {}
for path in (
    sorted(p for p in release.glob("*.glb") if not p.stem.endswith("-shared"))
    + sorted(release.glob("*scene.json"))
    + [release / "intersection.json"]
):
    xyz, colors, bounds = scene_geometry(path)
    if path.name in scene_sites:
        site = scene_sites[path.name]
        satellites[site["id"]] = satellite(site, xyz, colors)
        satellites[site["id"]]["street"] = street_geometry(site, path)
    sizes[path.stem] = np.ptp(bounds, axis=0).round(2).tolist()
    xyz = xyz @ camera
    xyz -= (xyz.max(0) + xyz.min(0)) / 2
    xyz /= max(np.abs(xyz[:, :2]).max(), 0.001) * 1.10
    xyz[:, 2] *= -0.95 / max(abs(xyz[:, 2]).max(), 1)
    size = 1440 if path.stem.endswith("scene") or path.stem == "intersection" else 384
    render(xyz, colors, size, size).save(out / (path.stem + ".webp"), quality=92)
(out / "sizes.json").write_text(json.dumps(sizes))
(satellite_dir / "index.json").write_text(json.dumps(satellites))
