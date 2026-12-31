"""glTF 2.0 fallback PBR and lossless shader attributes for the park."""

import io
import json
import struct
import zipfile
from functools import cache
from pathlib import Path

import numpy as np
import trimesh as tm
from PIL import Image, PngImagePlugin

ROOT = Path(__file__).resolve().parents[1] / "surfaces"
RECIPES = json.loads((ROOT / "recipes.json").read_text())


PHOTO_CREDIT = {
    "Copyright": "© 2026 Kerry Hatcher",
    "License": "CC-BY-4.0",
    "LicenseURL": "https://creativecommons.org/licenses/by/4.0/",
}
SOURCE = "https://github.com/kerryhatcher/mandatoryfuntime/blob/4efa1650847b3f1777ecf293fd1416aa99fdca5e/data/surfaces/"


def save_grass(image, path):
    info = PngImagePlugin.PngInfo()
    for key, value in PHOTO_CREDIT.items():
        info.add_itxt(key, value)
    info.add_itxt("Source", SOURCE + "grass.jpg")
    info.add_itxt(
        "Description", "Photo processed into grass texture and converted to PNG"
    )
    image.save(path, pnginfo=info)


def tag(mesh, parts):
    # Concatenation retains the vertex/index order. Save game coordinates before
    # centering or rotating the individual props, including the bridge.
    mesh.metadata["batches"] = [
        (
            p.metadata.get("recipe"),
            len(p.vertices),
            len(p.faces),
            np.asarray(p.vertices, dtype="<f4"),
            p.metadata.get("tint"),
        )
        for p in parts
    ]


def grass(mesh, origin):
    points = mesh.vertices + [origin[0], 0, origin[1]]
    mesh.metadata["batches"] = [
        ("RealGrass", len(points), len(mesh.faces), points, np.ones((len(points), 4)))
    ]


def unit(v):
    length = np.linalg.norm(v, axis=1)
    bad = ~np.isfinite(length) | (length < 1e-8)
    v = np.array(v, copy=True)
    v[bad] = [0.0, 1.0, 0.0]
    v[~bad] /= length[~bad, None]
    return v


def encoded(image):
    file = io.BytesIO()
    image.save(file, "JPEG", quality=92, subsampling=0)
    return file.getvalue()


@cache
def pictures(name):
    # Packed RG stores two signed slopes, B is perceptual roughness.
    relief = np.asarray(
        Image.open(ROOT / f"{name}-relief.jpg").convert("RGB"), dtype=np.float32
    )
    n = relief.copy()
    n[:, :, :2] = n[:, :, :2] / 127.5 - 1
    n[:, :, 2] = 1
    n = unit(n.reshape(-1, 3)).reshape(relief.shape)
    normal = Image.fromarray(np.rint((n + 1) * 127.5).astype("uint8"))
    mr = np.zeros_like(relief, dtype="uint8")
    mr[:, :, 1] = relief[:, :, 2]
    return (
        (ROOT / f"{name}.jpg").read_bytes(),
        encoded(normal),
        encoded(Image.fromarray(mr)),
    )


def projection(p, n, tint, recipe):
    angle = np.where(tint[:, 3] > 0.95, 0, tint[:, 3]) * 2 * np.pi
    right = np.stack([np.cos(angle), np.zeros(len(p)), np.sin(angle)], axis=1)
    down = np.stack([-right[:, 2], np.zeros(len(p)), right[:, 0]], axis=1)
    wall = np.abs(n[:, 1]) < 0.675
    right[wall] = unit(
        np.stack([n[wall, 2], np.zeros(wall.sum()), -n[wall, 0]], axis=1)
    )
    down[wall] = [0, -1, 0]
    uv = np.column_stack(((p * right).sum(1), (p * down).sum(1))) / recipe["form"][:2]
    if recipe["kind"] == "Panel":
        # The two faces share a photograph measured from the top of the wall.
        uv = np.clip(tint[:, :2] / recipe["form"][:2], 0.003, 0.997)
        right[wall] = np.abs(right[wall])
    tangent = unit(right - n * (n * right).sum(1)[:, None])
    sign = np.where((np.cross(n, tangent) * down).sum(1) < 0, -1.0, 1.0)
    return uv, np.column_stack([tangent, sign])


class Writer:
    def __init__(self):
        self.data = bytearray()
        self.doc = {
            "asset": {"version": "2.0", "generator": "mft-surfaces/1"},
            "accessors": [],
            "bufferViews": [],
            "meshes": [],
            "materials": [],
            "images": [],
            "textures": [],
        }
        self.materials = {}
        self.photos = {}

    def view(self, data, target=None):
        self.data.extend(bytes(-len(self.data) % 4))
        view = dict(buffer=0, byteLength=len(data), byteOffset=len(self.data))
        if target:
            view["target"] = target
        self.data.extend(data)
        self.doc["bufferViews"].append(view)
        return len(self.doc["bufferViews"]) - 1

    def accessor(self, a, indices=False, position=False):
        a = np.asarray(a, dtype="<u4" if indices else "<f4")
        assert len(a) and np.isfinite(a).all()
        obj = dict(
            bufferView=self.view(a.tobytes(), 34963 if indices else 34962),
            count=len(a),
            componentType=5125 if indices else 5126,
            type="SCALAR" if indices else f"VEC{a.shape[1]}",
        )
        if position:
            obj.update(min=a.min(0).tolist(), max=a.max(0).tolist())
        self.doc["accessors"].append(obj)
        return len(self.doc["accessors"]) - 1

    def texture(self, data, source=None, description=None):
        i = len(self.doc["textures"])
        image = dict(bufferView=self.view(data), mimeType="image/jpeg")
        if source:
            image["extras"] = dict(
                PHOTO_CREDIT, Source=SOURCE + source, Description=description
            )
        self.doc["images"].append(image)
        self.doc["textures"].append({"source": i})
        return {"index": i}

    def material(self, key, solid):
        name = key + (".solid" if solid else "")
        if name in self.materials:
            return self.materials[name]
        r = RECIPES[key]
        pbr = dict(metallicFactor=0.0, roughnessFactor=0.62)
        mat = dict(
            name=name,
            pbrMetallicRoughness=pbr,
            extras={"mft": dict(recipe=key, **r)},
            doubleSided=key in ("RealLeaves", "RealGrass"),
        )
        if key in ("RealWater", "RealFall"):
            pbr["roughnessFactor"] = 0.08 if key == "RealWater" else 0.3
        elif not solid:
            photo = r["over"]
            if photo not in self.photos:
                color, normal, roughness = pictures(photo)
                relief = f"{photo}-relief.jpg"
                self.photos[photo] = [
                    self.texture(
                        color, f"{photo}.jpg", "Photo processed into color map"
                    ),
                    self.texture(normal, relief, "Normal map from photo relief"),
                    self.texture(
                        roughness, relief, "Roughness packed from photo relief"
                    ),
                ]
            base, normal, rough = self.photos[photo]
            pbr.update(
                baseColorTexture=base,
                metallicRoughnessTexture=rough,
                roughnessFactor=1.0,
            )
            mat["normalTexture"] = dict(normal, scale=r["substrate"][2])
        index = len(self.doc["materials"])
        self.materials[name] = index
        self.doc["materials"].append(mat)
        return index

    def primitives(self, mesh):
        v = f = 0
        normals = unit(mesh.vertex_normals)
        batches = mesh.metadata.get("batches")
        if batches is None:
            batches = [(None, len(mesh.vertices), len(mesh.faces), None, None)]
        for key, n, m, game, tint in batches:
            section = slice(v, v + n)
            faces = mesh.faces[f : f + m] - v
            assert faces.min() >= 0 and faces.max() < n
            v += n
            f += m
            a = {
                "POSITION": self.accessor(mesh.vertices[section], position=True),
                "NORMAL": self.accessor(normals[section]),
            }
            prim = dict(
                attributes=a, indices=self.accessor(faces.ravel(), indices=True)
            )
            if mesh.visual.kind == "texture":
                color = np.ones((n, 3))
            else:
                color = mesh.visual.vertex_colors[section, :3] / 255.0
            if key in RECIPES:
                a["_MFT_POSITION"] = self.accessor(game)
                a["_MFT_TINT"] = self.accessor(tint)
                solid = bool(np.all(tint[:, 3] >= 2))
                prim["material"] = self.material(key, solid)
                if key not in ("RealWater", "RealFall"):
                    shade = tint[:, :3]
                    if RECIPES[key]["kind"] == "Panel":
                        shade = np.repeat(tint[:, 2:3], 3, axis=1)
                    color = np.clip(
                        shade * (1 if solid else RECIPES[key]["substrate"][3]),
                        0,
                        1,
                    )
                    if not solid:
                        uv, tangent = projection(
                            game, normals[section], tint, RECIPES[key]
                        )
                        a["TEXCOORD_0"] = self.accessor(uv)
                        a["TANGENT"] = self.accessor(tangent)
            elif mesh.visual.kind == "texture":
                # Other parcels in the intersection keep their own grass material.
                a["TEXCOORD_0"] = self.accessor(mesh.visual.uv)
                prim["material"] = len(self.doc["materials"])
                self.doc["materials"].append(
                    dict(
                        pbrMetallicRoughness=dict(
                            baseColorTexture=self.texture(
                                encoded(mesh.visual.material.baseColorTexture)
                            ),
                            metallicFactor=0,
                        )
                    )
                )
            a["COLOR_0"] = self.accessor(color)
            yield prim
        assert v == len(mesh.vertices) and f == len(mesh.faces)

    def save(self, scene, path):
        nodes = scene.graph.to_gltf(scene)
        self.doc.update(
            nodes=nodes["nodes"], scenes=[dict(nodes=nodes["scene_roots"])], scene=0
        )
        for name, mesh in scene.geometry.items():
            self.doc["meshes"].append(
                dict(name=name, primitives=list(self.primitives(mesh)))
            )
        self.data.extend(bytes(-len(self.data) % 4))
        self.doc["buffers"] = [dict(byteLength=len(self.data))]
        header = json.dumps(
            {k: v for k, v in self.doc.items() if v != []}, separators=(",", ":")
        ).encode()
        header += b" " * (-len(header) % 4)
        with path.open("wb") as file:
            file.write(
                struct.pack(
                    "<4sIII4s",
                    b"glTF",
                    2,
                    28 + len(header) + len(self.data),
                    len(header),
                    b"JSON",
                )
            )
            file.write(header)
            file.write(struct.pack("<I4s", len(self.data), b"BIN\0"))
            file.write(self.data)


def write(model, path):
    if isinstance(model, tm.Trimesh):
        scene = tm.Scene()
        scene.add_geometry(model, node_name=path.stem, geom_name=path.stem)
    else:
        scene = model
    Writer().save(scene, path)


def files():
    names = {
        photo + ending
        for r in RECIPES.values()
        for photo in [r["over"], r["under"]]
        for ending in [".jpg", "-relief.jpg"]
    }
    names.update(
        [
            "recipes.json",
            "surfaces.glsl",
            "surfaces.wgsl",
            "surfaces.wesl",
            "README.md",
            "PHOTOGRAPHY.md",
        ]
    )
    return [ROOT / name for name in sorted(names)]


def bundle(path):
    with zipfile.ZipFile(path, "w") as dst:
        for source in [ROOT.parent / "LICENSE", *files()]:
            dst.writestr(
                zipfile.ZipInfo(source.name),
                source.read_bytes(),
                compress_type=zipfile.ZIP_DEFLATED,
            )


def validate(game):
    assert (game / "PHOTOGRAPHY.md").read_bytes() == (
        ROOT / "PHOTOGRAPHY.md"
    ).read_bytes()
    with Image.open(game / "grass.png") as grass:
        assert PHOTO_CREDIT.items() <= grass.info.items()
    with zipfile.ZipFile(game / "surfaces.zip") as pack:
        for source in files():
            assert pack.read(source.name) == source.read_bytes()
    recipes = set()
    for path in game.glob("*.glb"):
        filename = path.name
        with (game / filename).open("rb") as f:
            f.seek(12)
            size, kind = struct.unpack("<I4s", f.read(8))
            assert kind == b"JSON"
            doc = json.loads(f.read(size))
            for material in doc.get("materials", []):
                pbr = material["pbrMetallicRoughness"]
                if "baseColorTexture" not in pbr:
                    continue
                textures = [pbr["baseColorTexture"]]
                photo = "mft" in material.get("extras", {})
                if photo:
                    textures.extend(
                        [material["normalTexture"], pbr["metallicRoughnessTexture"]]
                    )
                for texture in textures:
                    image = doc["images"][doc["textures"][texture["index"]]["source"]]
                    assert (
                        PHOTO_CREDIT.items() <= image.get("extras", {}).items()
                    ) == photo
            f.seek(8, 1)
            offset = f.tell()
            found = set()
            for mesh in doc["meshes"]:
                for prim in mesh["primitives"]:
                    if "material" not in prim:
                        continue
                    m = doc["materials"][prim["material"]]
                    if "mft" not in m.get("extras", {}):
                        continue
                    key = m["extras"]["mft"]["recipe"]
                    found.add(key)
                    attrs = prim["attributes"]
                    count = doc["accessors"][attrs["POSITION"]]["count"]
                    for semantic, dim in [("_MFT_POSITION", 3), ("_MFT_TINT", 4)]:
                        a = doc["accessors"][attrs[semantic]]
                        assert (a["count"], a["componentType"], a["type"]) == (
                            count,
                            5126,
                            f"VEC{dim}",
                        )
                        f.seek(
                            offset + doc["bufferViews"][a["bufferView"]]["byteOffset"]
                        )
                        values = np.fromfile(f, "<f4", count * dim).reshape(count, dim)
                        assert np.isfinite(values).all()
                    if mesh["name"] == "stream.water":
                        assert (
                            key == "RealWater"
                            and np.ptp(values[:, 0]) > 1
                            and np.allclose(values[:, 2], 1.25)
                        )
                    if key not in ["RealWater", "RealFall"] and not m["name"].endswith(
                        ".solid"
                    ):
                        assert "normalTexture" in m and "TANGENT" in attrs
                        assert {"baseColorTexture", "metallicRoughnessTexture"} <= m[
                            "pbrMetallicRoughness"
                        ].keys()
            recipes.update(found)
            if filename in ("terrain.glb", "terrain-surface.glb"):
                assert found == {"RealGrass"}
            if filename == "stream.glb":
                assert "RealWater" in found
    assert recipes == set(RECIPES)
