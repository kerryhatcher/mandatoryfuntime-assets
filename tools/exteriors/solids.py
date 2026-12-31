"""Strict topology tests on exported building GLBs. Never repair the input."""

import argparse
import json
from pathlib import Path

import numpy as np
import trimesh
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components

ROOT = Path(__file__).resolve().parents[2]
PACKS = ROOT / "parcels/us/ga/bibb"


def defects(mesh):
    """Return actionable failures in GLB-local metres, including split material seams."""
    vertices = np.asarray(mesh.vertices)
    faces = np.asarray(mesh.faces)
    if not len(faces):
        return ["empty mesh"]
    if not np.isfinite(vertices).all():
        return ["non-finite vertex"]
    if faces.min() < 0 or faces.max() >= len(vertices):
        return ["invalid vertex index"]

    # GLB normals, UVs and colours can split a corner into several vertices.
    # Only weld identical coordinates. A tolerance can hide a hairline opening.
    points, inverse = np.unique(vertices, axis=0, return_inverse=True)
    faces = inverse.reshape(-1)[faces]
    a, b, c = points[faces].transpose(1, 0, 2)
    flat = ~np.cross(b - a, c - a).any(axis=1)
    issues = []
    if flat.any():
        issues.append(f"{flat.sum()} degenerate triangles")

    edges = faces[:, [0, 1, 1, 2, 2, 0]].reshape(-1, 2)
    start, end = edges.T
    # Sort undirected edges while retaining their original face and direction.
    keys = np.minimum(start, end) * len(points) + np.maximum(start, end)
    order = keys.argsort()
    first = np.r_[0, np.flatnonzero(np.diff(keys[order])) + 1]
    counts = np.diff(np.r_[first, len(order)])
    for mask, label in ((counts == 1, "open"), (counts > 2, "non-manifold")):
        if mask.any():
            index = order[first[mask][0]]
            sample = points[edges[index]].tolist()
            issues.append(f"{mask.sum()} {label} edges, e.g. face {index // 3} {sample}")
    if issues:
        return issues

    pairs = order.reshape(-1, 2)
    flipped = start[pairs[:, 0]] == start[pairs[:, 1]]
    if flipped.any():
        return [f"{flipped.sum()} inconsistently wound edges"]

    # Parcels may contain multiple buildings. Test each edge-connected shell
    # independently so a large solid cannot mask a zero or negative volume.
    left, right = (pairs // 3).T
    graph = coo_matrix((np.ones(len(left), bool), (left, right)),
                       shape=(len(faces), len(faces)))
    n, labels = connected_components(graph, directed=False)
    # An edge-manifold mesh may still have two shells pinched at a vertex.
    _, first_corner, corners = np.unique(faces, return_index=True, return_inverse=True)
    owners = labels[first_corner // 3]
    if (owners[corners.reshape(faces.shape)] != labels[:, None]).any():
        return ["non-manifold vertex shared by shells"]

    # For a closed triangle shell E = 3F/2. Euler characteristic two rules
    # out through-holes and pinches within one consistently wound shell.
    chi = np.bincount(owners, minlength=n) - np.bincount(labels) // 2
    if (chi != 2).any():
        issues.append(f"{(chi != 2).sum()} shells with holes or pinched vertices")
    # Shift each shell to a local origin for the signed tetrahedron sum.
    origins = a[np.unique(labels, return_index=True)[1]]
    triple = np.einsum("ij,ij->i", a - origins[labels], np.cross(b - a, c - a))
    volume = np.bincount(labels, weights=triple) / 6
    invalid = ~np.isfinite(volume) | (volume <= 0)
    if invalid.any():
        issues.append(f"{invalid.sum()} shells with non-positive or invalid volume")
    return issues


def exterior_files(pack, game):
    """Include the core intersection shells, which own separate interior nodes."""
    nodes = json.loads((pack / "parcel-index.json").read_text())["nodes"]
    parents = {n["parent"] for n in nodes if n["kind"] == "interior"}
    paths = {game / pack.name / n["asset"] for n in nodes
             if n["kind"] == "exterior" or n["id"] in parents}
    # Also cover exports whose source index has not yet been refreshed.
    extra = game / pack.name / "exterior.glb"
    if extra.is_file():
        paths.add(extra)
    return sorted(paths)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ids", nargs="*", help="parcel IDs (default: all parcels)")
    parser.add_argument("--game", type=Path, default=ROOT / "target/game")
    args = parser.parse_args(argv)
    packs = sorted(p.parent for p in PACKS.glob("*/manifest.json"))
    if args.ids:
        packs = [pack for pack in packs if pack.name in args.ids]
        missing = set(args.ids) - {p.name for p in packs}
        if missing:
            parser.error(f"unknown parcels: {sorted(missing)}")
    tested = failed = 0
    for pack in packs:
        files = exterior_files(pack, args.game)
        if args.ids and not files:
            parser.error(f"no exterior declared or exported for {pack.name}")
        for path in files:
            tested += 1
            if not path.is_file():
                issues = ["missing export"]
            else:
                try:
                    scene = trimesh.load_scene(path, process=False)
                    issues = defects(scene.to_mesh())
                except (OSError, ValueError, IndexError, KeyError) as error:
                    issues = [f"invalid export: {error}"]
            if issues:
                failed += 1
                print(path.relative_to(args.game), " | ".join(issues), flush=True)
    print(f"Checked {tested} exterior models, {failed} failed")
    return int(not tested or failed > 0)


if __name__ == "__main__":
    raise SystemExit(main())
