"""Compile the local Rust recipes and export each parcel as a placed GLB group."""

import json
import math
import os
import subprocess
import sys
from collections import defaultdict
from pathlib import Path
from tempfile import TemporaryDirectory

import numpy as np
import trimesh as tm

ROOT = Path(__file__).resolve().parents[2]
PACKS = ROOT / "parcels/us/ga/bibb"
APPEARANCE = ("artwork", "signage")
sys.path.insert(0, str(ROOT / "tools"))
from exteriors import topography
import gameplay
import observations


def save(path, value):
    path.write_text(json.dumps(value, indent=2, allow_nan=False) + "\n")


def read(path):
    groups = defaultdict(list)
    with path.open("rb") as stream:
        info = json.loads(stream.readline())
        while header := stream.readline():
            group, material, rgb, count, indices, tinted = json.loads(header)

            def array(dtype, n, width):
                return np.fromfile(stream, dtype=dtype, count=n * width).reshape(
                    n, width
                )

            positions = array("<f4", count, 3)
            normals = array("<f4", count, 3)
            colors = np.ones((count, 4), dtype=np.float32)
            colors[:tinted] = array("<f4", tinted, 4)
            triangles = array("<u4", indices // 3, 3)
            # Grid and cellar cuts can leave isolated vertices without any faces.
            if indices == 0:
                continue
            if indices % 3 or triangles.max() >= count or not np.isfinite(colors).all():
                raise ValueError(f"Bad batch in {path} ({material})")
            # glTF vertex colours are linear. The game palette is sRGB.
            c = np.asarray(rgb)
            colors[:, :3] *= np.where(
                c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4
            )
            groups[group].append(
                (
                    positions,
                    normals,
                    np.rint(colors.clip(0, 1) * 255).astype("u1"),
                    triangles,
                )
            )
    return info, groups


def bounds(low, high):
    # Inverse of the pinned game's tools/usgs.py::to_block.
    x, z = np.meshgrid([low[0], high[0]], [low[2], high[2]])
    a, b = x.astype(float) - 3.1, -(z.astype(float) + 3.1)
    east = 111320 * math.cos(math.radians(32.8372))
    lon = -83.62823370 + (a * 0.81423298 + b * 0.58053824) / east
    lat = 32.83779450 + (-a * 0.58053824 + b * 0.81423298) / 110900
    return [lon.min(), lat.min(), lon.max(), lat.max()]


def generate(pack, raw):
    meta = json.loads((pack / "manifest.json").read_text())
    info, groups = read(raw / meta["module"])
    instances = info["shared_models"]
    if instances.keys() - groups.keys():
        raise ValueError(f"Shared models without geometry in {pack}")
    if not groups or any(
        info[k] != meta[k] for k in ("module", "parcel_ids", "address")
    ):
        raise ValueError(f"Recipe mismatch in {pack}")
    anchors = {
        r["id"]: r["xz"][0] for r in observations.read(pack)
        if r["representation"] == "generate"
    }
    if anchors.keys() - instances.keys():
        raise ValueError(f"Missing generated equipment in {pack}")
    return (*assemble(meta, groups, instances, anchors), info["gameplay"])


def assemble(meta, groups, instances, anchors=None):
    """Make pivot-relative meshes and placements for a single game asset pack."""
    origin = np.array(
        [meta["origin_game_xz"][0], 0, meta["origin_game_xz"][1]], dtype=np.float32
    )
    meshes = {}
    points = [p for batches in groups.values() for p, *_ in batches]
    low = np.min([p.min(axis=0) for p in points], axis=0)
    high = np.max([p.max(axis=0) for p in points], axis=0)
    nodes = [{"id": "scene", "kind": "scene", "asset": "scene.json"}]
    for name, batches in groups.items():
        pos, normals, rgba, faces = zip(*batches)
        offsets = np.cumsum([0] + [len(p) for p in pos[:-1]])
        triangles = np.concatenate([f + int(i) for f, i in zip(faces, offsets)])
        vertices = np.concatenate(pos)
        pivot = (vertices.min(axis=0) + vertices.max(axis=0)) / 2
        pivot[1] = vertices[:, 1].min()
        # A projecting lamp arm or handle should not shift the survey pivot.
        if anchors and name in anchors:
            pivot[[0, 2]] = anchors[name]
        # Replacements have different extents. Both variants share the parcel
        # origin so a different inscription never shifts the sign on the wall.
        if name in APPEARANCE:
            pivot = origin
        n = np.concatenate(normals)
        length = np.linalg.norm(n, axis=1)
        n[length < 1e-6] = [0, 1, 0]
        n /= np.linalg.norm(n, axis=1)[:, None]
        meshes[name] = tm.Trimesh(
            vertices=vertices - pivot,
            faces=triangles,
            vertex_normals=n,
            vertex_colors=np.concatenate(rgba),
            process=False,
        )
        nodes.append(
            {
                "id": name,
                "kind": name,
                "parent": "scene",
                "asset": name + ".glb",
                "xyz_m": (pivot - origin).tolist(),
            }
        )
    index = {"schema": 1, "parcel": meta, "bounds": bounds(low, high), "nodes": nodes}
    if instances:
        catalog = json.loads((ROOT / "shared/catalog.json").read_text())
        index["shared_models"] = {
            key: catalog[key] for key in sorted(set(instances.values()))
        }
        for node in nodes:
            if node["id"] in instances:
                node["model"] = instances[node["id"]]
                node["kind"] = "object"
    return index, meshes


def build(pack, raw, sampler):
    index, meshes, recipe = generate(pack, raw)
    meta = index["parcel"]
    if meta["id"] != "us/ga/bibb/" + pack.name:
        raise ValueError(f"Manifest mismatch for {pack}")
    gis = ROOT / "target/gis" / pack.name
    x, z, shape = topography.write(gis, index, meshes, sampler, pack)
    observations.write_layer(pack, gis, meshes)
    dest = write_pack(pack, ROOT / "target/game" / pack.name, index, meshes)
    gameplay.write(dest, meta, recipe, x, z, shape, exterior=True)
    source = pack / "names.json"
    names = json.loads(source.read_bytes()) if source.exists() else display_names(meta)
    if (
        names["schema"] != 1
        or names["parcel"] != meta["id"]
        or not all(
            isinstance(names[field], str) and names[field].strip()
            for field in ("name", "address")
        )
    ):
        raise ValueError(f"Wrong names for {pack}")
    save(dest / "names.json", names)
    return dest


def display_names(meta):
    return {
        "schema": 1,
        "parcel": meta["id"],
        "name": meta["name"],
        "address": meta["address"] or "Macon, Georgia",
    }


def same_mesh(a, b):
    """Allow at most one millimetre of drift from subtracting float32 world pivots."""
    return (
        a.vertices.shape == b.vertices.shape
        and np.array_equal(a.faces, b.faces)
        and np.array_equal(a.visual.vertex_colors, b.visual.vertex_colors)
        and np.array_equal(a.vertex_normals, b.vertex_normals)
        and np.allclose(a.vertices, b.vertices, rtol=0, atol=0.001)
    )


def write_pack(
    pack, dest, index, meshes, index_name="parcel-index.json", *, reuse=False
):
    meta = index["parcel"]
    dest.mkdir(parents=True, exist_ok=True)
    members = []
    prototypes = defaultdict(list)
    for node in index["nodes"][1:]:
        name = node["id"]
        if not name.replace("-", "").isalnum() or node["asset"] != name + ".glb":
            raise ValueError(name)
        mesh = meshes[name]
        if (
            mesh.is_empty
            or mesh.faces.min() < 0
            or mesh.faces.max() >= len(mesh.vertices)
            or not np.isfinite(mesh.vertices).all()
            or not np.isfinite(mesh.vertex_normals).all()
        ):
            raise ValueError(f"Invalid mesh in {pack}/{name}")
        # A street pack may contain many copies of a lamp. Keep one GLB for
        # matching local geometry, with a distinct transform and ID for each copy.
        model = node.get("model")
        asset = name
        if reuse and model:
            choices = prototypes[model]
            asset = next((key for key in choices if same_mesh(mesh, meshes[key])), name)
            if asset == name:
                choices.append(name)
            else:
                node["asset"] = asset + ".glb"
        if name == asset:
            scene = tm.Scene()
            scene.add_geometry(mesh, node_name=name, geom_name=name)
            file = dest / node["asset"]
            scene.export(file)
            loaded = tm.load_scene(file, process=False)
            if name not in loaded.graph.nodes_geometry or len(
                loaded.geometry[name].faces
            ) != len(mesh.faces):
                raise ValueError(f"Failed GLB round trip for {file}")
        matrix = np.eye(4)
        matrix[:3, 3] = node["xyz_m"]
        members.append(
            {
                "parcel": meta["id"],
                "asset": asset,
                "node": name,
                "matrix": matrix.tolist(),
            }
        )
    if not members:
        raise ValueError(f"No exterior in {pack}")
    save(
        dest / "scene.json",
        {
            "schema": "mft-group/1",
            "kind": "parcel",
            "parcel": meta["id"],
            "game_xz_origin": meta["origin_game_xz"],
            "members": members,
        },
    )
    save(dest / "placement.json", {m["node"]: m["matrix"] for m in members})
    save(dest / "manifest.json", meta)
    save(dest / index_name, index)
    if (pack / "wiki.md").is_file():
        (dest / "wiki.md").write_bytes((pack / "wiki.md").read_bytes())
    return dest


def render(packs, directory):
    """Use the same local equipment inputs for scene and gameplay exports."""
    equipment = {}
    for pack in packs:
        module = json.loads((pack / "manifest.json").read_text())["module"]
        equipment[module] = [
            r for r in observations.read(pack) if r["representation"] == "generate"
        ]
    save(Path(directory) / "equipment.json", equipment)
    cargo = Path(__file__).parent / "rust/Cargo.toml"
    subprocess.run(
        [
            "cargo",
            "run",
            "--quiet",
            "--locked",
            "--manifest-path",
            cargo,
            "--",
            *equipment,
        ],
        check=True,
        env=dict(os.environ, MFT_OUTPUT=str(directory)),
    )


def export(packs):
    if not packs:
        return
    with TemporaryDirectory() as directory:
        render(packs, directory)
        cargo = Path(__file__).parent / "rust/Cargo.toml"
        with subprocess.Popen(
            [
                "cargo",
                "run",
                "--quiet",
                "--locked",
                "--manifest-path",
                cargo,
                "--",
                "--terrain",
            ],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
        ) as sampler:
            for pack in packs:
                print(build(pack, Path(directory), sampler), flush=True)
            sampler.stdin.close()
            if sampler.wait():
                raise RuntimeError("Terrain sampling failed")


if __name__ == "__main__":
    packs = [PACKS / key for key in sys.argv[1:]] or sorted(
        f.parent
        for f in PACKS.glob("*/manifest.json")
        if "module" in json.loads(f.read_text())
    )
    for pack in packs:
        if not (pack / "geometry/mod.rs").is_file() or "module" not in json.loads(
            (pack / "manifest.json").read_text()
        ):
            sys.exit(
                f"No exterior recipe for {pack.name}. Use just export for the park intersection."
            )
    export(packs)
