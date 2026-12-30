"""Turn one game draw capture into independent scene-local mesh sources."""
from collections import defaultdict
import json
import math
from pathlib import Path
import sys

import numpy as np

from export import PACKS, ROOT, build, save
from snapshot import REV, WORK


def read(path):
    groups = defaultdict(list)
    with path.open("rb") as stream:
        info = json.loads(stream.readline())
        while header := stream.readline():
            group, material, rgb, count, indices, tinted = json.loads(header)
            def array(dtype, n, width):
                return np.fromfile(stream, dtype=dtype, count=n * width).reshape(n, width)

            positions = array("<f4", count, 3)
            normals = array("<f4", count, 3)
            colors = np.ones((count, 4), dtype=np.float32)
            colors[:tinted] = array("<f4", tinted, 4)
            triangles = array("<u4", indices // 3, 3)
            if indices % 3 or triangles.max() >= count or not np.isfinite(colors).all():
                raise ValueError(f"Bad batch in {path} ({material})")
            # glTF vertex colours are linear. The game palette is sRGB.
            c = np.asarray(rgb)
            colors[:, :3] *= np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4)
            groups[group].append((positions, normals, np.rint(colors.clip(0, 1) * 255).astype('u1'), triangles))
    return info, groups


def bounds(low, high):
    # Inverse of the pinned game's tools/usgs.py::to_block.
    x, z = np.meshgrid([low[0], high[0]], [low[2], high[2]])
    a, b = x.astype(float) - 3.1, -(z.astype(float) + 3.1)
    east = 111320 * math.cos(math.radians(32.8372))
    lon = -83.62823370 + (a * .81423298 + b * .58053824) / east
    lat = 32.83779450 + (-a * .58053824 + b * .81423298) / 110900
    return [lon.min(), lat.min(), lon.max(), lat.max()]


def seed_wiki(pack, meta, nodes):
    """Create editable model notes once, during conversion of a new parcel."""
    module = meta["module"]
    title = meta["name"].removesuffix(", Macon, Georgia")
    fields = dict(schema=1, parcel=meta["id"], title=title,
                  address=meta["address"] or "Macon, Georgia",
                  aliases=meta["parcel_ids"], tags=[n["id"] for n in nodes[1:]],
                  kind="model")
    base = f"https://github.com/kerryhatcher/mandatoryfuntime/tree/{REV}/src/world/parcels"
    for path in (f"{module}/mod.rs", f"{module}.rs"):
        if (WORK / "game/src/world/parcels" / path).is_file():
            base = base.replace("/tree/", "/blob/") + "/" + path
            break
    fields["sources"] = [dict(title=f"Game model · {module}", url=base)]
    fields["images"] = []
    with (pack / "wiki.md").open("x", encoding="utf-8") as out:
        out.write("---\n")
        for key, value in fields.items():
            out.write(f"{key}: {json.dumps(value, ensure_ascii=False)}\n")
        out.write(f"---\n\nThe model of {title} includes {', '.join(fields['tags'])}. "
                  "Its bounds follow the model geometry and may differ from surveyed parcel lines.\n")


def convert(module):
    info, groups = read(WORK / "raw" / module)
    # This registry entry removes a demolished map building. The church
    # already draws the courtyard, so keep the exclusion with that model.
    if module == "first_presbyterian_courtyard" and not groups:
        pack = PACKS / "Q074-0171"
        owner = json.loads((pack / "manifest.json").read_text())
        if owner["module"] != "first_presbyterian_church":
            raise ValueError("Import the church before its courtyard")
        info.update(draw_with=owner["id"], omit_map_building_at_game_xz=[-99.0, 15.0],
                    reason="The administration building was demolished in 2024. The church exterior includes the courtyard.")
        with (pack / "courtyard.json").open("x") as output:
            output.write(json.dumps(info, indent=2) + "\n")
        build(pack)
        return pack
    if info["module"] != module or not groups:
        raise ValueError(module)
    key = next(iter(info["parcel_ids"]), "site-" + module.replace("_", "-"))
    pack = PACKS / key
    pack.mkdir()
    points = [p for batches in groups.values() for p, *_ in batches]
    low = np.min([p.min(axis=0) for p in points], axis=0)
    high = np.max([p.max(axis=0) for p in points], axis=0)
    origin = np.round((low + high) / 2)
    origin[1] = 0
    title = module.replace("_", " ").title()
    if info["address"]:
        title = info["address"] if module[-1].isdigit() else title + " — " + info["address"]
    meta = dict(id="us/ga/bibb/" + key, name=title + ", Macon, Georgia", version="0.1.0",
                game_commit=REV, origin_game_xz=origin[[0, 2]].tolist(), **info,
                boundary="Model extent only, not a surveyed parcel boundary",
                credits="Kerry Hatcher (MIT), Macon-Bibb County GIS, © OpenStreetMap contributors (ODbL 1.0)")
    nodes = [dict(id="scene", kind="scene", asset="scene.json")]
    for name, batches in groups.items():
        pos, normals, rgba, faces = zip(*batches)
        offsets = np.cumsum([0] + [len(p) for p in pos[:-1]])
        triangles = np.concatenate([f + int(i) for f, i in zip(faces, offsets)])
        vertices = np.concatenate(pos)
        pivot = (vertices.min(axis=0) + vertices.max(axis=0)) / 2
        pivot[1] = vertices[:, 1].min()
        n = np.concatenate(normals)
        length = np.linalg.norm(n, axis=1)
        n[length < 1e-6] = [0, 1, 0]
        n /= np.linalg.norm(n, axis=1)[:, None]
        np.savez_compressed(pack / (name + ".npz"), positions=vertices - pivot,
                            triangles=triangles, normals=n, rgba=np.concatenate(rgba))
        nodes.append(dict(id=name, kind=name, parent="scene", asset=name + ".glb",
                          xyz_m=(pivot - origin).tolist()))
    seed_wiki(pack, meta, nodes)
    save(pack / "manifest.json", meta)
    save(pack / "parcel-index.json", dict(schema=1, parcel=meta, bounds=bounds(low, high), nodes=nodes))
    build(pack)
    return pack


if __name__ == "__main__":
    print(convert(sys.argv[1]).relative_to(ROOT))
