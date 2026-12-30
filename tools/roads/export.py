"""Build street tiles, the Poplar corridor, or individual road and junction assets."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from exteriors import export as meshes

SCOPE = "us/ga/bibb"
ROUTE = ROOT / "roads" / SCOPE / "poplar.json"
OUTPUT = ROOT / "target/game/poplar"


def packs(route):
    result = {}
    for kind, field in (("road", "edges"), ("intersection", "nodes")):
        for key in route[field]:
            if type(key) is not int or key in result:
                raise ValueError(f"Invalid or duplicate TIGER ID {key}")
            path = ROOT / (kind + "s") / SCOPE / str(key)
            meta = json.loads((path / "manifest.json").read_text())
            if (
                meta["id"] != f"{SCOPE}/{kind}s/{key}"
                or meta["kind"] != kind
                or meta["module"] != f"{kind}-{key}"
                or meta["game_commit"] != route["game_commit"]
                or meta["tlid" if kind == "road" else "tnid"] != key
                or not (path / "geometry/mod.rs").is_file()
            ):
                raise ValueError(f"Invalid recipe {path}")
            result[key] = (path, meta)
    return result


def validate(route, sources):
    links = {n: set() for n in route["nodes"]}
    for key in route["edges"]:
        edge = sources[key][1]
        a, b = edge["tnidf"], edge["tnidt"]
        if (
            edge["centerline_game_xz"][0] != sources[a][1]["point_game_xz"]
            or edge["centerline_game_xz"][-1] != sources[b][1]["point_game_xz"]
            or not edge["osm_way_ids"]
            or any(str(w) not in route["osm_ways"] for w in edge["osm_way_ids"])
        ):
            raise ValueError(f"Broken geometry or OSM link on {key}")
        links[a].add(key)
        links[b].add(key)
    for n, edges in links.items():
        if sorted(edges) != sources[n][1]["incident_tlids"]:
            raise ValueError(f"Wrong incident edges at {n}")
    visited = set()
    pending = [route["start"]]
    while pending:
        node = pending.pop()
        if node not in visited:
            visited.add(node)
            for key in links[node]:
                edge = sources[key][1]
                pending.extend([edge["tnidf"], edge["tnidt"]])
    if visited != set(links) or route["end"] not in visited:
        raise ValueError("Disconnected corridor")


def build(dest, raw, selected, route, sources):
    members = []
    x, z = route["origin_game_xz"]
    for key in selected:
        path, meta = sources[key]
        name = meta["module"]
        info, groups = meshes.read(raw / name)
        if info["module"] != name or set(groups) != {name}:
            raise ValueError(f"Missing geometry for {key}")
        index, models = meshes.assemble(meta, groups, {})
        meshes.write_pack(path, dest / str(key), index, models, "street-index.json")
        px, pz = meta["origin_game_xz"]
        matrix = np.eye(4)
        matrix[:3, 3] = [px - x, 0, pz - z]
        members.append(
            dict(parcel=meta["id"], node=name, asset="scene", matrix=matrix.tolist())
        )
    if set(selected) == set(sources):
        # Use the preview's two-level group format. Each child scene remains
        # independently usable, with the same game-space origin in both views.
        meta = dict(
            id=f"{SCOPE}/poplar",
            name="Washington Avenue and Poplar Street",
            kind="corridor",
            origin_game_xz=[x, z],
            game_commit=route["game_commit"],
        )
        meshes.save(dest / "manifest.json", meta)
        meshes.save(dest / "network.json", route)
        meshes.save(
            dest / "scene.json",
            dict(
                schema="mft-group/1",
                kind="intersection",
                parcel=meta["id"],
                game_xz_origin=[x, z],
                members=members,
            ),
        )
        (dest / "README.md").write_bytes((ROOT / "roads/README.md").read_bytes())


def archive_pack(archive, root, files):
    with ZipFile(archive, "w") as output:
        for file in sorted(files):
            output.writestr(
                ZipInfo(file.relative_to(root).as_posix()),
                file.read_bytes(),
                ZIP_DEFLATED,
                compresslevel=1,
            )


def bundle(dest, dist, sources):
    sums = dist / "SHA256SUMS"
    checks = {}
    if sums.exists():
        for line in sums.read_text().splitlines():
            digest, name = line.split("  ")
            checks[name] = digest
    dist.mkdir(exist_ok=True)
    files = [
        dest / name
        for name in ("network.json", "scene.json", "manifest.json", "README.md")
    ]
    downloads = []
    for key, (_, meta) in sources.items():
        members = [
            dest / str(key) / name
            for name in (
                "manifest.json",
                "wiki.md",
                "scene.json",
                "placement.json",
                "street-index.json",
                meta["module"] + ".glb",
            )
        ]
        files.extend(members)
        archive = dist / (meta["module"] + ".zip")
        archive_pack(archive, dest, members)
        checks[archive.name] = sha256(archive.read_bytes()).hexdigest()
        downloads.append(
            dict(
                id=meta["id"],
                name=meta["name"],
                kind=meta["kind"],
                file=archive.name,
                bytes=archive.stat().st_size,
                sha256=checks[archive.name],
                origin_game_xz=meta["origin_game_xz"],
            )
        )
    whole = dist / "roads-poplar.zip"
    archive_pack(whole, dest.parent, files)
    checks[whole.name] = sha256(whole.read_bytes()).hexdigest()
    index = dist / "roads-poplar.json"
    meshes.save(
        index,
        dict(
            schema="mft-streets/1",
            file=whole.name,
            sha256=checks[whole.name],
            assets=sorted(downloads, key=lambda item: item["origin_game_xz"]),
        ),
    )
    checks[index.name] = sha256(index.read_bytes()).hexdigest()
    sums.write_text("".join(f"{digest}  {name}\n" for name, digest in checks.items()))


def export_poplar(route, sources, selected):
    with TemporaryDirectory() as tmp:
        subprocess.run(
            [
                "cargo",
                "run",
                "--release",
                "--locked",
                "--quiet",
                "--manifest-path",
                ROOT / "tools/exteriors/rust/Cargo.toml",
                "--",
                "--roads",
                *(sources[k][1]["module"] for k in selected),
            ],
            check=True,
            env=dict(os.environ, MFT_OUTPUT=tmp),
        )
        build(OUTPUT, Path(tmp), selected, route, sources)


def main():
    import network

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ids", nargs="*", help="poplar, tile, TIGER ID or module name")
    parser.add_argument(
        "--bundle",
        action="store_true",
        help="Append street archives to a staged release",
    )
    args = parser.parse_args()
    if args.ids and args.bundle:
        parser.error("Bundle a complete build only")
    route = json.loads(ROUTE.read_bytes())
    sources = packs(route)
    validate(route, sources)
    if args.ids == ["poplar"] or (
        args.ids and all(k.isdecimal() and int(k) in sources for k in args.ids)
    ):
        selected = (
            list(sources)
            if args.ids == ["poplar"]
            else list(dict.fromkeys(map(int, args.ids)))
        )
        export_poplar(route, sources, selected)
        print(f"Built {len(selected)} street assets in {OUTPUT}")
        return
    tiles = network.load(sources)
    try:
        selected = network.select(tiles, args.ids)
    except ValueError as e:
        parser.error(str(e))
    poplar = [
        int(m["poplar"])
        for group in selected.values()
        for m in group.values()
        if "poplar" in m
    ]
    if poplar:
        export_poplar(route, sources, [k for k in sources if k in poplar])
    network.export(tiles, selected)
    if args.bundle:
        bundle(OUTPUT, ROOT / "dist", sources)
        network.bundle(tiles)


if __name__ == "__main__":
    main()
