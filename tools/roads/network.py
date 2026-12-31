"""Build individual street packs and manageable one-kilometre preview groups."""

from collections import defaultdict
from concurrent.futures import ProcessPoolExecutor
from functools import partial
from hashlib import file_digest, sha256
import json
import math
import os
from pathlib import Path
import re
import shutil
import subprocess
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

from import_poplar import COMMIT, CREDITS, ROOT, SCOPE
from exteriors import export as meshes
import observations

BASE = ROOT / "roads" / SCOPE
OUT = ROOT / "target/game/roads"
DIST = ROOT / "dist"
TILE = re.compile(r"streets-x(-?\d+)-z(-?\d+)")
MODULE = re.compile(r"(road|intersection)-(?:osm-)?\d+(?:-approach)?")


def load(poplar):
    network = json.loads((BASE / "network.json").read_bytes())
    if network["game_commit"] != COMMIT or network["tile_size_m"] != 1000:
        raise ValueError("Incompatible street data")
    assets = network["assets"]
    for key, (_, meta) in poplar.items():
        module = meta["module"]
        x, z = (math.floor(p / 1000) for p in meta["origin_game_xz"])
        if module in assets:
            raise ValueError(f"Duplicate Poplar section {key}")
        assets[module] = dict(meta, tile=f"streets-x{x}-z{z}", poplar=str(key))
    tiles = defaultdict(dict)
    for module, meta in assets.items():
        if not MODULE.fullmatch(module) or not TILE.fullmatch(meta["tile"]):
            raise ValueError(f"Invalid street ID {module}")
        tiles[meta["tile"]][module] = meta
    return tiles


def select(tiles, ids):
    """Resolve CLI arguments against the index, never as filesystem paths."""
    if not ids:
        return tiles
    available = {k: tile for tile, group in tiles.items() for k in group}
    selected = defaultdict(dict)
    for arg in ids:
        if arg in tiles:
            selected[arg].update(tiles[arg])
            continue
        aliases = (
            [arg] if not arg.isdecimal() else ["road-" + arg, "intersection-" + arg]
        )
        keys = [k for k in aliases if k in available]
        if len(keys) != 1:
            raise ValueError(f"Unknown or ambiguous street section {arg}")
        key = keys[0]
        tile = available[key]
        selected[tile][key] = tiles[tile][key]
    return selected


def recipes(tile, group):
    pending = {key for key, meta in group.items() if "poplar" not in meta}
    for folder in ("roads", "intersections"):
        path = ROOT / folder / SCOPE / "network" / (tile + ".jsonl")
        if not path.exists():
            continue
        for line in path.read_bytes().splitlines():
            key = json.loads(line.split(b",", 1)[0][1:])
            if key in pending:
                pending.remove(key)
                yield line + b"\n"
    if pending:
        raise ValueError(f"Missing street recipes for {sorted(pending)}")


def render(raw, selected):
    command = [
        "cargo",
        "run",
        "--release",
        "--locked",
        "--quiet",
        "--manifest-path",
        ROOT / "tools/exteriors/rust/Cargo.toml",
        "--",
        "--network",
    ]
    with subprocess.Popen(
        command, env=dict(os.environ, MFT_OUTPUT=str(raw)), stdin=subprocess.PIPE
    ) as process:
        for tile, group in sorted(selected.items()):
            process.stdin.writelines(recipes(tile, group))
        process.stdin.close()
        if process.wait():
            raise RuntimeError("Street mesh generation failed")


def meta_for(key, record):
    kind = key.split("-")[0]
    return dict(
        id=f"{SCOPE}/{kind}s/{key.removeprefix(kind + '-')}",
        kind=kind,
        module=key,
        game_commit=COMMIT,
        version="0.1.0",
        credits=CREDITS,
        **record,
    )


def member(key, meta, x, z):
    px, pz = meta["origin_game_xz"]
    return dict(
        node=key,
        parcel=meta["id"],
        asset="scene",
        matrix=[[1, 0, 0, px - x], [0, 1, 0, 0], [0, 0, 1, pz - z], [0, 0, 0, 1]],
    )


def write_section(source, dest, meta, raw):
    """Write the surface and its separately selectable street furniture."""
    key = meta["module"]
    info, groups = meshes.read(raw / key)
    models = info["shared_models"]
    # A building cut can consume every surface triangle while leaving a
    # street light visible. Require a nonempty scene and every named object.
    if info["module"] != key or not groups or set(groups) - {key} != set(models):
        raise ValueError(f"Missing geometry for {key}")
    index, geometry = meshes.assemble(meta, groups, models)
    meshes.write_pack(source, dest, index, geometry, "street-index.json", reuse=True)
    observations.write_layer(source, dest, geometry)


def section_files(pack):
    """Include only the current scene's dependencies, once per asset."""
    scene = json.loads((pack / "scene.json").read_bytes())
    assets = {member["asset"] for member in scene["members"]}
    if not assets or not all(re.fullmatch("[a-zA-Z0-9-]+", name) for name in assets):
        raise ValueError(f"Invalid street assets in {pack}")
    manifest = pack / "manifest.json"
    layers = []
    if manifest.exists():
        meta = json.loads(manifest.read_bytes())
        source = ROOT / (meta["kind"] + "s") / SCOPE / pack.name
        layers = observations.check_layer(source, pack)
    return layers + [
        pack / name
        for name in (
            "manifest.json",
            "scene.json",
            "placement.json",
            "street-index.json",
            "wiki.md",
            *(name + ".glb" for name in sorted(assets)),
        )
    ]


def build_tile(job):
    raw, tile, group, complete = job
    a, b = map(int, TILE.fullmatch(tile).groups())
    x, z = 1000 * a + 500, 1000 * b + 500
    dest = OUT / tile
    members = []
    for key, record in sorted(group.items()):
        if "poplar" in record:
            meta = record
            pack = dest / record["poplar"]
            shutil.copytree(
                OUT.parent / "poplar" / record["poplar"], pack, dirs_exist_ok=True
            )
            # copytree merges into previous builds, including any stale GIS layer.
            source = ROOT / (meta["kind"] + "s") / SCOPE / pack.name
            observations.write_layer(source, pack)
        else:
            meta = meta_for(key, record)
            pack = dest / meta["id"].split("/")[-1]
            source = ROOT / (meta["kind"] + "s") / SCOPE / pack.name
            write_section(source, pack, meta, raw)
            (pack / "wiki.md").write_text(
                f"# {meta['name']}\n\n{key} · Macon, Georgia · {tile}\n\n"
                f"Geometry from game snapshot {COMMIT}. "
                "See manifest.json for source references and placement.\n\n"
                + CREDITS
                + ".\n"
            )
        members.append(member(key, meta, x, z))
    if complete:
        meta = dict(
            id=f"{SCOPE}/{tile}",
            name=f"Macon streets ({a}, {b})",
            kind="street-tile",
            origin_game_xz=[x, z],
            game_commit=COMMIT,
            credits=CREDITS,
        )
        meshes.save(dest / "manifest.json", meta)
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
    return len(members)


def build(raw, tiles, selected):
    jobs = [
        (raw, tile, group, group.keys() == tiles[tile].keys())
        for tile, group in sorted(selected.items())
    ]
    if len(jobs) == 1:
        count = build_tile(jobs[0])
    else:
        with ProcessPoolExecutor(max_workers=min(4, os.cpu_count() or 1)) as pool:
            count = sum(pool.map(build_tile, jobs))
    print(f"Built {count} sections in {len(jobs)} street tiles", flush=True)


def export(tiles, selected):
    with TemporaryDirectory() as tmp:
        raw = Path(tmp)
        render(raw, selected)
        build(raw, tiles, selected)


def archive(tile, *, directory):
    dest = OUT / tile
    scene = json.loads((dest / "scene.json").read_bytes())
    paths = [dest / "scene.json", dest / "manifest.json"]
    for m in scene["members"]:
        pack = dest / m["parcel"].split("/")[-1]
        paths.extend(section_files(pack))
    output = directory / (tile + ".zip")
    with ZipFile(output, "w") as zipfile:
        for path in sorted(paths):
            zipfile.writestr(
                ZipInfo(path.relative_to(OUT).as_posix()),
                path.read_bytes(),
                ZIP_DEFLATED,
                compresslevel=1,
            )
    return dict(
        file=output.name,
        sha256=sha256(output.read_bytes()).hexdigest(),
        bytes=output.stat().st_size,
        origin_game_xz=scene["game_xz_origin"],
        sections=[m["node"] for m in scene["members"]],
    )


def bundle(tiles):
    # Keep GitHub's asset count independent of the number of street tiles.
    # The CDN expands the transport ZIP back to the original indexed files.
    transport = DIST / "street-tiles.zip"
    with TemporaryDirectory(dir=DIST) as tmp:
        folder = Path(tmp)
        with ProcessPoolExecutor(max_workers=min(4, os.cpu_count() or 1)) as pool:
            downloads = list(pool.map(partial(archive, directory=folder), sorted(tiles)))
        with ZipFile(folder / transport.name, "w") as bundle_zip:
            for tile in downloads:
                name = tile["file"]
                bundle_zip.writestr(ZipInfo(name), (folder / name).read_bytes())
        (folder / transport.name).replace(transport)
    index = DIST / "roads-network.json"
    meshes.save(
        index,
        dict(
            schema="mft-street-tiles/1",
            credits=CREDITS,
            game_commit=COMMIT,
            names={k: v["name"] for group in tiles.values() for k, v in group.items()},
            tiles=downloads,
        ),
    )
    sums = DIST / "SHA256SUMS"
    lines = [
        line
        for line in sums.read_text().splitlines()
        if not re.search(r"  (?:streets-x-?\d+-z-?\d+\.zip|street-tiles\.zip|roads-network\.json)$", line)
    ]
    with transport.open("rb") as stream:
        lines.append(file_digest(stream, "sha256").hexdigest() + "  " + transport.name)
    lines.append(sha256(index.read_bytes()).hexdigest() + "  " + index.name)
    sums.write_text("\n".join(lines) + "\n")
