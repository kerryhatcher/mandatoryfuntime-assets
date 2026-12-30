"""Build the reviewed Terminal Station corridor, individual rail sections or tiles."""

import argparse
import json
import math
import os
import re
import shutil
import subprocess
import sys
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

from import_terminal import BASE, COMMIT, ROOT

sys.path.insert(0, str(ROOT / "tools"))
from exteriors import export as meshes

OUT = ROOT / "target/game/railroads"
CORRIDOR = "terminal-station"
SITE = "terminal-station-site"
NEIGHBORS = ["R073-0399", "site-macon-bus-station"]
CREDITS = "Kerry Hatcher (MIT), Macon-Bibb County GIS, USGS, © OpenStreetMap contributors (ODbL 1.0)"
TILE = re.compile(r"rails-x(-?\d+)-z(-?\d+)")


def load(base=BASE):
    index = json.loads((base / "network.json").read_bytes())
    if (index["schema"], index["game_commit"], index["tile_size_m"]) != (
        "mft-railroads/1",
        COMMIT,
        1000,
    ):
        raise ValueError("Incompatible railroad network")
    assets = index["assets"]
    recipes = {}
    for path in sorted((base / "network").glob("*.jsonl")):
        if not TILE.fullmatch(path.stem):
            raise ValueError(f"Invalid railroad tile {path}")
        for line in path.read_bytes().splitlines():
            key, record = json.loads(line)
            if (
                not re.fullmatch("rail-[a-z0-9-]+", key)
                or key not in assets
                or key in recipes
            ):
                raise ValueError(f"Unexpected rail section {key}")
            meta = assets[key]
            x, z = [math.floor(n / 1000) for n in meta["origin_game_xz"]]
            if path.stem != meta["tile"] or path.stem != f"rails-x{x}-z{z}":
                raise ValueError(f"Wrong tile for {key}")
            if len(record["xyz"]) < 2 or meta["kind"] != (
                "deck" if "width" in record else "ground"
            ):
                raise ValueError(f"Bad rail geometry for {key}")
            recipes[key] = line
    if not recipes or recipes.keys() != assets.keys():
        raise ValueError("Missing rail sections")
    return assets, recipes


def select(assets, ids):
    if not ids:
        return set(assets)
    keys = set()
    for arg in ids:
        if arg in (CORRIDOR, SITE):
            keys.update(assets)
        elif arg in assets:
            keys.add(arg)
        elif group := {k for k, m in assets.items() if m["tile"] == arg}:
            keys.update(group)
        else:
            raise ValueError(f"Unknown rail section or tile {arg}")
    return keys


def render(raw, recipes, keys):
    cargo = ROOT / "tools/exteriors/rust/Cargo.toml"
    subprocess.run(
        [
            "cargo",
            "run",
            "--quiet",
            "--locked",
            "--release",
            "--manifest-path",
            cargo,
            "--",
            "--railroads",
        ],
        input=b"".join(recipes[k] + b"\n" for k in sorted(keys)),
        env=dict(os.environ, MFT_OUTPUT=str(raw)),
        check=True,
    )


def write_section(raw, dest, key, source):
    info, groups = meshes.read(raw / key)
    if info["module"] != key or set(groups) != {key}:
        raise ValueError(f"Missing geometry for {key}")
    meta = {
        **source,
        "id": f"us/ga/bibb/railroads/{key}",
        "module": key,
        "game_commit": COMMIT,
        "credits": CREDITS,
        "version": "0.1.0",
    }
    index, geometry = meshes.assemble(meta, groups, {})
    meshes.write_pack(BASE, dest, index, geometry, "railroad-index.json")
    (dest / "wiki.md").write_text(
        f"# {source['name']}\n\nTerminal Station pilot, Macon, Georgia. "
        f"Game snapshot {COMMIT}. See manifest.json for source endpoints and origin.\n\n{CREDITS}.\n"
    )
    return meta


def aggregate(dest, name, origin, members):
    dest.mkdir(parents=True, exist_ok=True)
    placed = []
    for key, meta in sorted(members.items()):
        x, z = meta["origin_game_xz"]
        placed.append(
            {
                "node": key,
                "parcel": meta["id"],
                "asset": "scene",
                "matrix": [
                    [1, 0, 0, x - origin[0]],
                    [0, 1, 0, 0],
                    [0, 0, 1, z - origin[1]],
                    [0, 0, 0, 1],
                ],
            }
        )
    parcel = f"us/ga/bibb/railroads/{name}"
    meshes.save(
        dest / "manifest.json",
        {
            "id": parcel,
            "name": name,
            "game_commit": COMMIT,
            "origin_game_xz": origin,
            "credits": CREDITS,
            "kind": "railroad-group",
        },
    )
    meshes.save(
        dest / "scene.json",
        {
            "schema": "mft-group/1",
            "kind": "intersection",
            "parcel": parcel,
            "game_xz_origin": origin,
            "members": placed,
        },
    )


def build(ids, out=OUT):
    assets, recipes = load()
    keys = select(assets, ids)
    corridor = out / CORRIDOR
    members = {}
    with TemporaryDirectory() as tmp:
        render(Path(tmp), recipes, keys)
        for key in sorted(keys):
            members[key] = write_section(Path(tmp), corridor / key, key, assets[key])
    if keys == assets.keys():
        aggregate(corridor, CORRIDOR, [640, 140], members)
    for tile in sorted({assets[k]["tile"] for k in keys}):
        group = {k for k, m in assets.items() if m["tile"] == tile}
        if group <= keys:
            x, z = TILE.fullmatch(tile).groups()
            for k in group:
                shutil.copytree(corridor / k, out / tile / k, dirs_exist_ok=True)
            aggregate(
                out / tile,
                tile,
                [1000 * int(x), 1000 * int(z)],
                {k: members[k] for k in group},
            )
    if SITE in ids:
        # Flatten the optional context group. The two-level reader expects
        # parcel scenes under a group, never a group inside another group.
        meshes.export([meshes.PACKS / k for k in NEIGHBORS])
        for k in keys:
            shutil.copytree(corridor / k, out / SITE / k, dirs_exist_ok=True)
        for k in NEIGHBORS:
            src = ROOT / "target/game" / k
            shutil.copytree(src, out / SITE / k, dirs_exist_ok=True)
            members[k] = json.loads((src / "manifest.json").read_bytes())
        aggregate(out / SITE, SITE, [640, 140], members)
    print(f"Built {len(keys)} rail sections in {out}")


def archive(folder, dist, keys):
    # Include only the dependencies of this build. A previous export can
    # leave unrelated GLBs in the output directory.
    paths = [folder / "manifest.json", folder / "scene.json"]
    bounds = []
    single = keys == [folder.name]
    for k in keys:
        pack = folder if single else folder / k
        if not single:
            paths.extend([pack / "manifest.json", pack / "scene.json"])
        scene = json.loads((pack / "scene.json").read_bytes())
        if [(m["asset"], m["node"]) for m in scene["members"]] != [(k, k)]:
            raise ValueError(f"Incomplete rail section {k}")
        paths.extend(
            pack / name
            for name in ("railroad-index.json", "placement.json", "wiki.md", k + ".glb")
        )
        bounds.append(json.loads((pack / "railroad-index.json").read_bytes())["bounds"])
    output = dist / (folder.name + ".zip")
    with ZipFile(output, "w") as z:
        for path in sorted(paths):
            info = ZipInfo(path.relative_to(folder.parent).as_posix())
            z.writestr(info, path.read_bytes(), compress_type=ZIP_DEFLATED)
    return {
        "file": output.name,
        "sections": keys,
        "bytes": output.stat().st_size,
        "origin_game_xz": json.loads((folder / "manifest.json").read_bytes())[
            "origin_game_xz"
        ],
        "bounds": [(min if i < 2 else max)(b[i] for b in bounds) for i in range(4)],
        "sha256": sha256(output.read_bytes()).hexdigest(),
    }


def bundle(out=OUT, dist=ROOT / "dist/railroads"):
    assets, _ = load()
    dist.mkdir(parents=True, exist_ok=True)
    tiles = sorted({m["tile"] for m in assets.values()})
    all_keys = sorted(assets)
    downloads = [archive(out / CORRIDOR / key, dist, [key]) for key in all_keys]
    downloads.append(archive(out / CORRIDOR, dist, all_keys))
    for tile in tiles:
        downloads.append(
            archive(
                out / tile, dist, [k for k in all_keys if assets[k]["tile"] == tile]
            )
        )
    index = dist / "railroads-network.json"
    meshes.save(
        index,
        {
            "schema": "mft-railroad-downloads/1",
            "scope": CORRIDOR,
            "game_commit": COMMIT,
            "credits": CREDITS,
            "assets": assets,
            "downloads": downloads,
        },
    )
    (dist / "SHA256SUMS").write_text(
        "".join(f"{d['sha256']}  {d['file']}\n" for d in downloads)
        + f"{sha256(index.read_bytes()).hexdigest()}  {index.name}\n"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ids", nargs="*")
    parser.add_argument(
        "--bundle",
        action="store_true",
        help="Stage the complete pilot in dist/railroads",
    )
    args = parser.parse_args()
    if args.bundle and args.ids:
        parser.error("Bundle a complete build only")
    build(args.ids)
    if args.bundle:
        bundle()
