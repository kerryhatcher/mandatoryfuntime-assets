"""Render the actual exported geometry to transparent isometric WebP thumbnails."""

import json
from pathlib import Path

import moderngl as gl
import numpy as np
import trimesh
from PIL import Image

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


def geometry(path, transform):
    if path.suffix == ".glb":
        model = trimesh.load_scene(path, process=False)
        for node in model.graph.nodes_geometry:
            matrix, key = model.graph[node]
            yield transform @ matrix, model.geometry[key]
        return
    group = json.loads(path.read_text())
    for member in group["members"]:
        asset = sites[member["parcel"]]["assets"][member["asset"]]
        yield from geometry(
            release / asset["url"].split("/")[-1], transform @ member["matrix"]
        )


sizes = {}
for path in (
    sorted(p for p in release.glob("*.glb") if not p.stem.endswith("-shared"))
    + sorted(release.glob("*scene.json"))
):
    positions, colors = [], []
    bounds = []
    for matrix, mesh in geometry(path, np.eye(4)):
        vertices = trimesh.transform_points(mesh.vertices, matrix)
        bounds.extend([vertices.min(0), vertices.max(0)])
        positions.append(vertices[mesh.faces].reshape(-1, 3) @ camera)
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
    xyz = np.concatenate(positions)
    sizes[path.stem] = np.ptp(bounds, axis=0).round(2).tolist()
    xyz -= (xyz.max(0) + xyz.min(0)) / 2
    xyz /= max(np.abs(xyz[:, :2]).max(), 0.001) * 1.10
    xyz[:, 2] *= -0.95 / max(abs(xyz[:, 2]).max(), 1)
    size = 384
    if path.stem.endswith("scene"):
        size = 640 if sites[json.loads(path.read_text())["parcel"]].get("module") else 1440
    fb = ctx.simple_framebuffer((size * 2, size * 2), components=4)
    fb.use()
    fb.clear()
    buffer = ctx.buffer(np.column_stack((xyz, np.concatenate(colors))).astype("f4"))
    vao = ctx.simple_vertex_array(program, buffer, "position", "rgb")
    vao.render()
    img = Image.frombytes("RGBA", fb.size, fb.read(components=4)).transpose(
        Image.Transpose.FLIP_TOP_BOTTOM
    )
    img.resize((size, size), Image.Resampling.LANCZOS).save(
        out / (path.stem + ".webp"), quality=92
    )
    for resource in [vao, buffer, fb]:
        resource.release()
(out / "sizes.json").write_text(json.dumps(sizes))
