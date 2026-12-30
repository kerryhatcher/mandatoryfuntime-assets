"""Build a parcel group from portable, indexed exterior meshes."""
import json
from pathlib import Path
import sys

import numpy as np
import trimesh as tm

ROOT = Path(__file__).resolve().parents[2]
PACKS = ROOT / "parcels/us/ga/bibb"


def save(path, value):
    path.write_text(json.dumps(value, indent=2, allow_nan=False) + "\n")


def build(pack):
    meta = json.loads((pack / "manifest.json").read_text())
    index = json.loads((pack / "parcel-index.json").read_text())
    if index["parcel"] != meta or meta["id"] != "us/ga/bibb/" + pack.name:
        raise ValueError(f"Manifest mismatch for {pack}")
    dest = ROOT / "target/game" / pack.name
    dest.mkdir(parents=True, exist_ok=True)
    members = []
    for node in index["nodes"][1:]:
        name = node["id"]
        if name not in ("exterior", "grounds") or node["asset"] != name + ".glb":
            raise ValueError(name)
        with np.load(pack / (name + ".npz"), allow_pickle=False) as data:
            mesh = tm.Trimesh(vertices=data["positions"], faces=data["triangles"],
                              vertex_normals=data["normals"], vertex_colors=data["rgba"],
                              process=False)
        if (mesh.is_empty or mesh.faces.min() < 0 or mesh.faces.max() >= len(mesh.vertices)
                or not np.isfinite(mesh.vertices).all() or not np.isfinite(mesh.vertex_normals).all()):
            raise ValueError(f"Invalid mesh in {pack}/{name}")
        scene = tm.Scene()
        scene.add_geometry(mesh, node_name=name, geom_name=name)
        file = dest / node["asset"]
        scene.export(file)
        loaded = tm.load_scene(file, process=False)
        if name not in loaded.graph.nodes_geometry or len(loaded.geometry[name].faces) != len(mesh.faces):
            raise ValueError(f"Failed GLB round trip for {file}")
        matrix = np.eye(4)
        matrix[:3, 3] = node["xyz_m"]
        members.append(dict(parcel=meta["id"], asset=name, node=name, matrix=matrix.tolist()))
    if not members:
        raise ValueError(f"No exterior in {pack}")
    save(dest / "scene.json", dict(schema="mft-group/1", kind="parcel", parcel=meta["id"],
                                  game_xz_origin=meta["origin_game_xz"], members=members))
    save(dest / "placement.json", {m["node"]: m["matrix"] for m in members})
    save(dest / "manifest.json", meta)
    save(dest / "parcel-index.json", index)
    if (pack / "wiki.md").is_file():
        (dest / "wiki.md").write_bytes((pack / "wiki.md").read_bytes())
    return dest


if __name__ == "__main__":
    packs = [PACKS / key for key in sys.argv[1:]] or sorted({p.parent for p in PACKS.glob("*/*.npz")})
    for pack in packs:
        print(build(pack))
