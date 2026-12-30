"""Assemble exported sites and nearby street packs for local seam inspection."""

import argparse
import json
import re
from pathlib import Path

import numpy as np
import shapely as sh
from shapely.affinity import affine_transform
from terrain import GAME_TO_WGS

ROOT = Path(__file__).resolve().parents[1]
GAME = ROOT / "target/game"


def review(keys, corridor):
    output = ROOT / "target/site-review" / keys[0]
    output.mkdir(parents=True, exist_ok=True)
    members = []

    def include(folder, node):
        scene = json.loads((folder / "scene.json").read_text())
        key = scene["parcel"].split("/")[-1]
        if key != node or scene["kind"] != "parcel":
            raise ValueError(f"Wrong scene in {folder}")
        link = output / key
        if not link.exists():
            link.symlink_to(folder, target_is_directory=True)
        if link.resolve() != folder.resolve():
            raise ValueError(f"Conflicting scene at {link}")
        matrix = np.eye(4)
        matrix[[0, 2], 3] = np.subtract(scene["game_xz_origin"], origin)
        members.append(
            dict(
                parcel=scene["parcel"], asset="scene", node=node, matrix=matrix.tolist()
            )
        )

    primary = ROOT / "parcels/us/ga/bibb" / keys[0]
    meta = json.loads((primary / "manifest.json").read_text())
    origin = meta["origin_game_xz"]
    land = sh.from_geojson((primary / meta["site_boundary"]).read_text())
    frame = affine_transform(land, (~GAME_TO_WGS).to_shapely()).buffer(10)
    for key in keys:
        include(GAME if key == "Q073-0648" else GAME / key, key)
    if corridor:
        street = GAME / corridor
        network = json.loads((street / "scene.json").read_text())
        for member in network["members"]:
            key = member["parcel"].split("/")[-1]
            if not key.isdecimal():
                raise ValueError(f"Expected a TIGER ID in {street}")
            folder = street / key
            bounds = json.loads((folder / "street-index.json").read_text())["bounds"]
            if frame.intersects(
                affine_transform(sh.box(*bounds), (~GAME_TO_WGS).to_shapely())
            ):
                include(folder, key)
    path = output / "scene.json"
    group = dict(
        schema="mft-group/1",
        kind="intersection",
        parcel="local/review",
        game_xz_origin=origin,
        members=members,
    )
    path.write_text(json.dumps(group, indent=2) + "\n")
    print(f"{len(members)} packs. Run just preview {path.relative_to(ROOT)}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("sites", nargs="+")
    parser.add_argument("--corridor")
    args = parser.parse_args()
    if not all(
        re.fullmatch(r"[A-Za-z0-9_-]+", key)
        for key in args.sites + ([args.corridor] if args.corridor else [])
    ):
        parser.error("Use local pack IDs")
    review(args.sites, args.corridor)
