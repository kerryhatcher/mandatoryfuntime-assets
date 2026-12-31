"""Verify the exact files a user receives, including GLB streams and placement."""

import argparse
import json
import struct
import subprocess
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile

import inventory as inv
import numpy as np
import pack
import seams
from regional import DIST, OUT, catalog, coords, load, select


def check(condition, description):
    if not condition:
        raise ValueError(description)


def arrays(data):
    magic, version, length, n, typ = struct.unpack_from("<4sIIII", data)
    check(
        (magic, version, length, typ) == (b"glTF", 2, len(data), 0x4E4F534A), "Bad GLB"
    )
    doc = json.loads(data[20 : 20 + n])
    size = len(data) - 28 - n
    check(
        struct.unpack_from("<I4s", data, 20 + n) == (size, b"BIN\0")
        and doc["buffers"] == [{"byteLength": size}],
        "Invalid or external buffer",
    )
    streams = []
    for i, (dtype, cols, component) in enumerate(
        [("<f4", 3, 5126), ("<f4", 3, 5126), ("u1", 4, 5121), ("<u4", 3, 5125)]
    ):
        view = doc["bufferViews"][i]
        a = doc["accessors"][i]
        total = a["count"] * (1 if i == 3 else cols)
        check(
            a["bufferView"] == i
            and a["componentType"] == component
            and view["byteLength"] == total * np.dtype(dtype).itemsize,
            "Invalid accessor",
        )
        streams.append(
            np.frombuffer(
                data, dtype, offset=28 + n + view["byteOffset"], count=total
            ).reshape(-1, cols)
        )
    return streams


def load_scene(folder):
    subprocess.run(
        [inv.ROOT / "target/release/mft-preview", "--check", "scene.json"],
        check=True,
        cwd=folder,
        stdout=subprocess.DEVNULL,
    )


def tile(name, info, zipped=False, preview=False, edges=None):
    layer, x, z = coords(name)
    dest = OUT / layer / name
    records = load(name, info)
    files = {p.name for p in dest.iterdir()}
    meta = json.loads((dest / "manifest.json").read_bytes())
    scene = json.loads((dest / "scene.json").read_bytes())
    items = json.loads((dest / "features.json").read_bytes())
    placement = json.loads((dest / "placement.json").read_bytes())
    gis = json.loads((dest / "footprints.geojson").read_bytes())
    check({f["id"] for f in gis["features"]} == records.keys(), name)
    check(meta["recipe"] == info["sha256"] and meta["game_commit"] == inv.COMMIT, name)
    check(
        scene["schema"] == "mft-group/1"
        and scene["kind"] == "parcel"
        and scene["parcel"] == meta["id"] == inv.SCOPE + "/" + name,
        name,
    )
    origin = scene["game_xz_origin"]
    check(origin == meta["origin_game_xz"] == [1000 * x + 500, 1000 * z + 500], name)
    check(len(items) == meta["members"] == len(scene["members"]) > 0, name)
    keys = {m["node"] for m in items}
    bases = (
        {
            f"base-x{i}-z{j}"
            for i in range(max(-41, x * 4), min(41, x * 4 + 4))
            for j in range(max(-41, z * 4), min(41, z * 4 + 4))
        }
        if layer == "landcover"
        else set()
    )
    check(
        len(keys) == len(items)
        and keys == placement.keys()
        and keys == bases | (records.keys() - set(meta["masked"])),
        name,
    )
    check(
        not meta["masked"]
        or layer == "landcover"
        and set(meta["masked"]) <= records.keys(),
        name,
    )
    check(
        files
        == {
            "features.json",
            "manifest.json",
            "placement.json",
            "scene.json",
            "footprints.geojson",
        }
        | {k + ".glb" for k in keys},
        name,
    )
    for item, m in zip(items, scene["members"]):
        key = item["node"]
        check(key == m["asset"] == m["node"] and m["parcel"] == meta["id"], key)
        px, y, pz = item["xyz"]
        check(
            y == 0
            and placement[key]
            == m["matrix"]
            == pack.matrix(px - origin[0], pz - origin[1]),
            key,
        )
        path = dest / (key + ".glb")
        check(not path.is_symlink(), key)
        data = path.read_bytes()
        check(sha256(data).hexdigest() == item["sha256"], key)
        points, normals, colors, faces = arrays(data)
        check(
            len(faces) == item["triangles"] > 0
            and faces.max() < len(points) == len(normals) == len(colors),
            key,
        )
        check(
            np.isfinite(points).all()
            and np.isfinite(normals).all()
            and np.allclose((normals**2).sum(axis=1), 1, atol=1e-5),
            key,
        )
        check(
            np.allclose(
                np.array(pack.bounds(points)) + item["xyz"],
                item["bounds"],
                atol=0.001,
                rtol=0,
            ),
            key,
        )
        if edges is not None and key in bases:
            edges.add(item, points, faces)
    check(sum(m["triangles"] for m in items) == meta["triangles"], name)
    if zipped:
        with ZipFile(DIST / (name + ".zip")) as bundle:
            check(
                sorted(bundle.namelist()) == sorted(name + "/" + f for f in files), name
            )
            for f in files:
                check(bundle.read(name + "/" + f) == (dest / f).read_bytes(), f)
            if preview:
                with TemporaryDirectory() as tmp:
                    bundle.extractall(tmp)
                    load_scene(Path(tmp) / name)
    elif preview:
        load_scene(dest)
    return meta


def check_index(layer, manifests):
    index = json.loads((DIST / (layer + ".json")).read_bytes())
    expected = {k: v for k, v in manifests.items() if coords(k)[0] == layer}
    check(
        index["schema"] == "mft-region-bundles/1"
        and index["complete"] is True
        and index["credits"] == inv.CREDITS
        and index["game_commit"] == inv.COMMIT
        and index["tiles"].keys() == expected.keys(),
        layer,
    )
    neighbors = {}
    for name, meta in expected.items():
        archive = DIST / (name + ".zip")
        entry = index["tiles"][name]
        check(
            entry["file"] == archive.name
            and entry["bytes"] == archive.stat().st_size
            and entry["sha256"] == sha256(archive.read_bytes()).hexdigest()
            and all(
                entry[k] == meta[k]
                for k in ("members", "triangles", "bounds", "origin_game_xz")
            ),
            name,
        )
        for other in meta["intersects"]:
            neighbors.setdefault(other, []).append(name)
    check(index["neighbors"] == neighbors, layer + " spill list")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ids", nargs="*")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--all", action="store_true")
    mode.add_argument("--pilot", action="store_true")
    parser.add_argument("--bundle", action="store_true")
    parser.add_argument("--preview", action="store_true")
    args = parser.parse_args()
    if args.pilot and args.ids:
        parser.error("Choose a pilot or explicit IDs")
    tiles = catalog()
    names = select(tiles, None, args.ids, args.all)
    edges = seams.Edges()
    manifests = {}
    total = 0
    for i, name in enumerate(names):
        meta = tile(name, tiles[name], args.bundle, args.preview, edges)
        manifests[name] = meta
        total += meta["triangles"]
        if i % 25 == 0:
            print(f"Checked {i + 1}/{len(names)} {name}", flush=True)
    if args.all:
        if args.bundle:
            for layer in inv.LAYERS:
                check_index(layer, manifests)
        check(
            edges.count == 2 * 82 * 81 and len(edges.waiting) == 4 * 82,
            "Incomplete terrain",
        )
    print(f"Matched {edges.count:,} shared base edges")
    print(f"Checked {len(names)} regional tiles, {total:,} triangles")


if __name__ == "__main__":
    main()
