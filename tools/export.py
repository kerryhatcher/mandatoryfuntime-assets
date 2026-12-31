"""Build the full intersection from the checkout or unpacked source archive."""

import json
from pathlib import Path
from tempfile import TemporaryDirectory

import numpy as np
import park
import materials
import observations
from sites import PACK, SITES


def build_all(root):
    members = []
    park_meta = json.loads((PACK / "manifest.json").read_text())
    reference = park_meta["origin_game_xz"]
    results = []
    for key in (PACK.name, *SITES):
        pack = PACK.parent / key
        meta = json.loads((pack / "manifest.json").read_text())
        subdir = "" if pack == PACK else key
        game, gis = root / "game" / subdir, root / "gis" / subdir
        for folder in (game, gis):
            folder.mkdir(exist_ok=True, parents=True)
        bounds = park.build(pack, meta, game, gis)
        index = json.loads((game / "parcel-index.json").read_bytes())
        observations.write_layer(pack, gis, {n["id"] for n in index["nodes"]})
        offset = np.eye(4)
        offset[[0, 2], 3] = np.subtract(meta["origin_game_xz"], reference)
        members.append(
            dict(
                parcel=meta["id"],
                asset="scene",
                node=meta.get("model", "park"),
                matrix=offset.tolist(),
            )
        )
        (game / "manifest.json").write_bytes((pack / "manifest.json").read_bytes())
        (game / "wiki.md").write_bytes((pack / "wiki.md").read_bytes())
        results.append((pack, meta, game, gis, bounds))
    # Each transform is relative to the selected model root, including when
    # a building belongs to another parcel in the combined intersection.
    intersection = []
    # Process the park last so its index includes both neighboring interiors.
    for (_, site, game, _, _), member in reversed(
        list(zip(results, members, strict=True))
    ):
        offset = np.asarray(member["matrix"])
        index_path = game / "parcel-index.json"
        index = json.loads(index_path.read_text())
        placement = json.loads((game / "placement.json").read_text())
        layers = {}
        for node in index["nodes"]:
            if node["kind"] != "interior":
                continue
            shell = node["parent"]
            link = dict(parcel=site["id"], asset=node["id"], exterior=shell)
            layers[shell] = [dict(link, translation_m=[0.0, 0.0, 0.0])]
            layers.setdefault("scene", []).append(
                dict(link, translation_m=[r[3] for r in placement[shell][:3]])
            )
            intersection.append(
                dict(link, translation_m=(offset @ placement[shell])[:3, 3].tolist())
            )
        if game == root / "game":
            layers["intersection"] = intersection
        index["interiors"] = layers
        index_path.write_text(json.dumps(index, indent=2) + "\n")
    group = dict(
        schema="mft-group/1",
        kind="intersection",
        parcel=park_meta["id"],
        game_xz_origin=reference,
        members=members,
    )
    (root / "game/intersection.json").write_text(json.dumps(group, indent=2) + "\n")
    materials.bundle(root / "game/surfaces.zip")
    (root / "game/PHOTOGRAPHY.md").write_bytes(
        (materials.ROOT / "PHOTOGRAPHY.md").read_bytes()
    )
    return results


if __name__ == "__main__":
    target = Path(__file__).resolve().parents[1] / "target"
    target.mkdir(exist_ok=True)
    # Publish only complete files after all parcel builds have succeeded.
    with TemporaryDirectory(dir=target) as tmp:
        stage = Path(tmp)
        build_all(stage)
        for file in stage.rglob("*"):
            if file.is_file():
                dest = target / file.relative_to(stage)
                dest.parent.mkdir(exist_ok=True, parents=True)
                file.replace(dest)
        for obsolete in [
            "scene.glb",
            "intersection.glb",
            *(f"{key}/scene.glb" for key in SITES),
        ]:
            (target / "game" / obsolete).unlink(missing_ok=True)
