"""Write independent, pivot-relative GLBs and tile scenes."""

import json
import math
import shutil
import struct
import zipfile
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory

import inventory as inv
import numpy as np
import shapely as sh
from regional import OUT, coords, generate, load, requests
from shapely.affinity import affine_transform


def save(path, data):
    path.write_text(inv.compact(data) + "\n")


def matrix(x, z):
    return [[1, 0, 0, x], [0, 1, 0, 0], [0, 0, 1, z], [0, 0, 0, 1]]


def bounds(positions):
    return [positions.min(axis=0).tolist(), positions.max(axis=0).tolist()]


def geometry(parts):
    # Keep the Rust surface normals and linear color bytes from exteriors.read.
    pos, normals, colors, indices = zip(*parts)
    offsets = np.cumsum([0] + [len(v) for v in pos[:-1]], dtype="<u4")
    faces = np.concatenate([tri + base for tri, base in zip(indices, offsets)])
    xyz = np.concatenate(pos)
    n = np.concatenate(normals)
    if not np.isfinite(xyz).all() or not np.isfinite(n).all():
        raise ValueError("Nonfinite mesh")
    a, b, c = xyz[faces.T]
    area = np.cross(b - a, c - a)
    valid = (area != 0).any(axis=1)
    faces = faces[valid]
    if not len(faces):
        return None
    lengths = np.linalg.norm(n, axis=1)
    bad = lengths < 1e-8
    n[bad] = [0, 1, 0]
    n[~bad] /= lengths[~bad, None]
    return xyz, n, np.concatenate(colors), faces


def glb(path, name, arrays):
    """Single glTF primitive, four aligned streams, no external buffers or textures."""
    pos, n, c, faces = arrays
    doc = dict(
        asset=dict(version="2.0", generator="mft-region", copyright=inv.CREDITS),
        scene=0,
        scenes=[dict(nodes=[0])],
        nodes=[dict(name=name, mesh=0)],
        meshes=[
            dict(
                name=name,
                primitives=[
                    dict(attributes=dict(POSITION=0, NORMAL=1, COLOR_0=2), indices=3)
                ],
            )
        ],
        bufferViews=[],
        accessors=[],
    )
    size = 0
    for i, (values, component, shape) in enumerate(
        [
            (pos, 5126, "VEC3"),
            (n, 5126, "VEC3"),
            (c, 5121, "VEC4"),
            (faces.ravel(), 5125, "SCALAR"),
        ]
    ):
        doc["bufferViews"].append(
            dict(
                buffer=0,
                byteOffset=size,
                byteLength=values.nbytes,
                target=34963 if i == 3 else 34962,
            )
        )
        doc["accessors"].append(
            dict(bufferView=i, componentType=component, count=len(values), type=shape)
        )
        size += values.nbytes
    doc["accessors"][2]["normalized"] = True
    lo, hi = bounds(pos)
    doc["accessors"][0].update(min=lo, max=hi)
    doc["buffers"] = [dict(byteLength=size)]
    raw = inv.compact(doc).encode()
    raw += b" " * (-len(raw) % 4)
    with path.open("wb") as f:
        f.write(
            struct.pack(
                "<4sIIII", b"glTF", 2, 28 + len(raw) + size, len(raw), 0x4E4F534A
            )
        )
        f.write(raw)
        f.write(struct.pack("<I4s", size, b"BIN\0"))
        for v in arrays:
            f.write(v.tobytes())


def place(dest, key, parts):
    arrays = geometry(parts)
    if arrays is None:
        return None
    pos, n, c, faces = arrays
    lo, hi = bounds(pos)
    x, z = [round((lo[i] + hi[i]) / 2, 3) for i in [0, 2]]
    pos[:, 0] -= x
    pos[:, 2] -= z
    file = dest / (key + ".glb")
    glb(file, key, arrays)
    return dict(
        node=key,
        xyz=[x, 0, z],
        bounds=[lo, hi],
        triangles=len(faces),
        sha256=sha256(file.read_bytes()).hexdigest(),
    )


def save_scene(dest, name, origin, items):
    key = inv.SCOPE + "/" + name
    members = []
    for item in items:
        x, _, z = item["xyz"]
        node = item["node"]
        members.append(
            dict(
                parcel=key,
                asset=node,
                node=node,
                matrix=matrix(x - origin[0], z - origin[1]),
            )
        )
    if not members:
        raise ValueError(f"No geometry in {name}")
    save(
        dest / "scene.json",
        dict(
            schema="mft-group/1",
            kind="parcel",
            parcel=key,
            game_xz_origin=origin,
            members=members,
        ),
    )
    save(dest / "placement.json", {m["node"]: m["matrix"] for m in members})


def footprint(key, kind, shape, **kwargs):
    ll = affine_transform(shape, inv.GAME_TO_WGS.to_shapely())
    return dict(
        type="Feature",
        id=key,
        properties=dict(kind=kind, **kwargs),
        geometry=sh.geometry.mapping(sh.orient_polygons(ll)),
    )


def replace_folder(stage, dest):
    # Complete the pack before replacing the previous generation.
    old = stage.parent / "previous"
    if dest.exists():
        dest.rename(old)
    try:
        stage.rename(dest)
    except OSError:
        if old.exists():
            old.rename(dest)
        raise


def finish(stage, name, info, features, items):
    layer, x, z = coords(name)
    origin = [1000 * x + 500, 1000 * z + 500]
    drawn = {m["node"] for m in items}
    masked = sorted(features.keys() - drawn)
    if masked and layer == "buildings":
        raise ValueError(f"Missing shells {masked}")
    items.sort(key=lambda f: f["node"])
    footprints = []
    for key, (rec, shape) in features.items():
        props = {
            k: v for k, v in rec.items() if k in ("height", "rise", "parent", "src")
        }
        footprints.append(
            footprint(key, rec["kind"], shape, drawn=key in drawn, **props)
        )
    gs = dict(type="FeatureCollection", features=footprints)
    save(stage / "footprints.geojson", gs)
    save_scene(stage, name, origin, items)
    all_bounds = np.array([m["bounds"] for m in items]).reshape(-1, 3)
    lo, hi = bounds(all_bounds)
    spills = set()
    for item in items:
        a, b = item["bounds"]
        for i in range(math.floor(a[0] / 1000), math.ceil(b[0] / 1000)):
            for j in range(math.floor(a[2] / 1000), math.ceil(b[2] / 1000)):
                if (i, j) != (x, z):
                    spills.add(inv.tile_name(layer, i, j))
    manifest = dict(
        schema="mft-region-tile/1",
        id=inv.SCOPE + "/" + name,
        name=name,
        kind=layer,
        origin_game_xz=origin,
        game_commit=inv.COMMIT,
        credits=inv.CREDITS,
        recipe=info["sha256"],
        bounds=[lo, hi],
        intersects=sorted(spills),
        masked=masked,
        members=len(items),
        triangles=sum(m["triangles"] for m in items),
    )
    save(stage / "manifest.json", manifest)
    save(stage / "features.json", items)
    return manifest


def build(binary, tiles, names):
    # Sort jobs by requested tile. The generator holds just one native square.
    current = {}

    def jobs():
        for name in names:
            features = load(name, tiles[name])
            current[name] = features
            tasks = list(requests(name, features))
            for i, req in enumerate(tasks):
                yield (name, i == len(tasks) - 1), req

    with TemporaryDirectory(dir=OUT) as tmp:
        root = Path(tmp)
        stage = root / "pack"
        items = []
        for (name, last), native, groups in generate(binary, jobs()):
            stage.mkdir(exist_ok=True)
            for key, parts in groups.items():
                if key == "base":
                    key = f"base-x{native[0]}-z{native[1]}"
                item = place(stage, key, parts)
                if item:
                    item["kind"] = (
                        current[name][key][0]["kind"]
                        if key in current[name]
                        else "base"
                    )
                    items.append(item)
            if last:
                layer = coords(name)[0]
                meta = finish(stage, name, tiles[name], current.pop(name), items)
                dest = OUT / layer / name
                dest.parent.mkdir(exist_ok=True)
                replace_folder(stage, dest)
                if (root / "previous").exists():
                    shutil.rmtree(root / "previous")
                gis = inv.ROOT / "target/gis" / layer / name
                gis.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(dest / "footprints.geojson", gis / "footprints.geojson")
                print(name, meta["members"], meta["triangles"], flush=True)
                items = []


def archive(dest, target):
    with zipfile.ZipFile(target, "w") as bundle:
        for f in sorted(dest.iterdir()):
            if not f.is_file() or f.is_symlink():
                raise ValueError(f)
            bundle.writestr(
                zipfile.ZipInfo(dest.name + "/" + f.name),
                f.read_bytes(),
                zipfile.ZIP_DEFLATED,
                compresslevel=1,
            )
    return dict(
        file=target.name,
        bytes=target.stat().st_size,
        sha256=sha256(target.read_bytes()).hexdigest(),
    )


def single(name, key):
    layer = coords(name)[0]
    source = OUT / layer / name
    entries = json.loads((source / "features.json").read_bytes())
    records = json.loads((source / "footprints.geojson").read_bytes())
    by_id = {f["id"]: f["properties"] for f in records["features"]}
    parent = by_id[key].get("parent", key)
    selected = {parent} | {
        k for k, props in by_id.items() if props.get("parent") == parent
    }
    items = [m for m in entries if m["node"] in selected]
    if {m["node"] for m in items} != selected:
        raise ValueError(f"No complete visible feature {key}")
    records["features"] = [f for f in records["features"] if f["id"] in selected]
    with TemporaryDirectory(dir=OUT) as tmp:
        dest = Path(tmp) / "pack"
        dest.mkdir()
        for item in items:
            shutil.copy(source / (item["node"] + ".glb"), dest)
        origin = next(m["xyz"][::2] for m in items if m["node"] == key)
        save_scene(dest, key, origin, items)
        save(
            dest / "manifest.json",
            dict(
                id=inv.SCOPE + "/" + key,
                name=key,
                kind=layer,
                origin_game_xz=origin,
                game_commit=inv.COMMIT,
                credits=inv.CREDITS,
            ),
        )
        save(dest / "features.json", items)
        save(dest / "footprints.geojson", records)
        replace_folder(dest, OUT / layer / key)
    return OUT / layer / key
