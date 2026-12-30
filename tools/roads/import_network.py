"""Partition the game's drawn streets into editable road and junction recipes.

The reference datasets name and subdivide existing surfaces. They never create
pavement or remove an unmapped street. All distances are in game metres.
"""

import argparse
from collections import Counter, defaultdict
from hashlib import sha256
import json
import math
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory

import fiona
import numpy as np
import shapely as sh

from import_poplar import COMMIT, DATA, ROOT, SCOPE, footprint, records, xz, zones

BASE = ROOT / "roads" / SCOPE
RUST = DATA.parent
SIZE = 1000
POP = set(dict(zones()))
# These four parking aisles are entirely beneath the parking deck at R073-0337.
# The game's surface cutter removes all their triangles. Do not publish empty packs.
COVERED = {1301774155, 1301774158, 1355731422, 1355731424}
# site-macon-bus-station/geometry/underpass.rs owns both lanes and footways
# below the railway. Clip before deciding whether a pack has visible asphalt.
UNDERPASS = sh.box(578, 316, 666, 340)
STATIC = {"lamp", "car", "hydrant", "device", "bridge", "pier", "slab"}


def compact(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"), allow_nan=False)


def geometry(points):
    return sh.LineString(points)


def references(edges, osm):
    # Keep only features within the game's map. An edge can have its far end outside.
    edges_by_id, nodes, names = {}, {}, defaultdict(set)
    with fiona.open("zip://" + str(edges.resolve())) as data:
        for f in data:
            p = f.properties
            if p["ROADFLG"] != "Y":
                continue
            points = [xz(*pt) for pt in f.geometry.coordinates]
            if geometry(points).distance(sh.Point(0, 35)) > 10300:
                continue
            key, a, b = p["TLID"], p["TNIDF"], p["TNIDT"]
            edges_by_id[key] = dict(
                tlid=key,
                tnidf=a,
                tnidt=b,
                fullname=p["FULLNAME"],
                mtfcc=p["MTFCC"],
                centerline_game_xz=points,
            )
            for n, pt in ((a, points[0]), (b, points[-1])):
                nodes[n] = pt
                if p["FULLNAME"]:
                    names[n].add(p["FULLNAME"])
    raw = json.loads(osm.read_bytes())
    pos = {
        v["id"]: xz(v["lon"], v["lat"]) for v in raw["elements"] if v["type"] == "node"
    }
    ways = {}
    for v in raw["elements"]:
        if v["type"] != "way" or v["tags"].get("highway") in {
            "footway",
            "steps",
            "elevator",
            "track",
            "path",
            "construction",
            "pedestrian",
            "services",
        }:
            continue
        points = [pos[i] for i in v["nodes"]]
        if len(points) > 1 and geometry(points).length > 0:
            ways[v["id"]] = dict(
                tags=v["tags"], node_ids=v["nodes"], centerline_game_xz=points
            )
    junctions = {
        k: dict(tnid=k, point_game_xz=pt, streets=sorted(names[k]))
        for k, pt in nodes.items()
    }
    return edges_by_id, junctions, ways


def samples(line, spacing):
    count = max(1, math.ceil(line.length / spacing))
    return [line.interpolate((i + 0.5) / count, normalized=True) for i in range(count)]


def partition(edges, nodes, ways):
    # A junction gets the first few metres of each approach. Keep parallel
    # carriageways separate. Private drives often have only an OSM reference.
    seeds = {}

    def add(pt, key):
        seeds.setdefault((round(pt.x, 3), round(pt.y, 3)), key)

    for key, node in sorted(nodes.items()):
        add(sh.Point(node["point_game_xz"]), f"intersection-{key}")
    lines = []
    for key, edge in sorted(edges.items()):
        line = geometry(edge["centerline_game_xz"])
        lines.append(line)
        inset = min(13.0, line.length / 2)
        for d in np.linspace(
            inset, line.length - inset, 1 + math.ceil((line.length - 2 * inset) / 12)
        ):
            add(line.interpolate(d), f"road-{key}")
    tree = sh.STRtree(lines)
    points, keys = [], []
    for key, way in sorted(ways.items()):
        pts = samples(geometry(way["centerline_game_xz"]), 10)
        points.extend(pts)
        keys.extend([key] * len(pts))
    points = np.asarray(points)
    near = sh.distance(points, tree.geometries[tree.nearest(points)])
    for i in np.flatnonzero(near > 10):
        add(points[i], f"road-osm-{keys[i]}")
    print(f"Partitioning at {len(seeds)} reference points", flush=True)
    cells = sh.voronoi_polygons(sh.MultiPoint(list(seeds)), ordered=True)
    by_key = defaultdict(list)
    for key, cell in zip(seeds.values(), sh.get_parts(cells), strict=True):
        by_key[key].append(cell)
    regions = [sh.coverage_union_all(c) for c in by_key.values()]
    return (
        list(by_key),
        sh.STRtree(regions),
        sh.STRtree(sh.points(list(seeds))),
        list(seeds.values()),
    )


def poplar():
    # Subtract only the measured sections already present, including the short
    # fitted approaches. Restore lines that left the original corridor.
    ids = set()
    slabs = set()
    fitted = []
    for key in POP:
        pack = (
            ROOT
            / ("roads" if (BASE / str(key)).is_dir() else "intersections")
            / SCOPE
            / str(key)
        )
        src = (pack / "geometry/mod.rs").read_text()
        ids.update(re.findall(r" id=([\w-]+)", src))
        for a, b in re.findall(r"draw_section\(s, (\d+), (\d+)\)", src):
            slabs.update(range(int(a), int(b)))
        for raw in re.findall(r"Mat::Asphalt, &(\[.*?\]), -2\);", src):
            fitted.append(sh.Polygon(json.loads(raw)))
    return ids, slabs, sh.union_all(fitted)


def objects(skip):
    road = False
    deck = -1
    for words in records(DATA / "bridges.txt"):
        if words[0] == "bridge":
            road = words[1] == "road"
            deck += int(road)
        elif words[0] == "pier" and road:
            width, heading, x, y, z = map(float, words[1:])
            yield ["pier", [width, heading, y, deck], [[x, z]]]
    for words in records(DATA / "street-devices.txt"):
        if words[0] in {"unlit", "wall-light"}:  # Divider lights belong to the underpass.
            continue
        ident = next(v[3:] for v in words if v.startswith("id="))
        if ident not in skip:
            yield ["device", ident, [list(map(float, words[1:3]))]]


def pieces(shape):
    if shape.is_empty or shape.area < 0.0001:
        return
    if shape.geom_type != "Polygon":
        for part in shape.geoms:
            yield from pieces(part)
    elif shape.interiors:
        yield from pieces(sh.constrained_delaunay_triangles(shape))
    else:
        yield [
            [round(x, 4), round(z, 4)]
            for x, z in list(sh.orient_polygons(shape).exterior.coords)[:-1]
        ]


def split(plan, regions):
    keys, tree, seed_tree, owners = regions
    ids, slabs, fitted = poplar()
    crop = footprint()
    sh.prepare(crop)
    sh.prepare(fitted)
    groups = defaultdict(list)
    stats = Counter()

    def add(key, cmd):
        # Existing packs keep their IDs and bytes. Extra approaches have their
        # own names even when they belong to an existing Poplar TNID.
        if (
            key.split("-")[-1].isdigit()
            and int(key.split("-")[-1]) in POP
            and "osm" not in key
        ):
            key += "-approach"
        groups[key].append(cmd)

    def source():
        with plan.open() as stream:
            yield from map(json.loads, stream)
        yield from objects(ids)

    decks = []

    def draw(commands):
        centers = sh.points(
            [
                p[len(p) // 2]
                if k == "bridge"
                else (sum(v[0] for v in p) / len(p), sum(v[1] for v in p) / len(p))
                for k, _, p in commands
            ]
        )
        nearest = seed_tree.nearest(centers)
        for cmd, pt, i in zip(commands, centers, nearest, strict=True):
            kind, arg, points = cmd
            key = owners[i]
            stats[kind] += 1
            if kind == "bridge":
                # A bridge can cross an unrelated road. Use the bridge way if
                # present, otherwise the road at the start of the deck.
                if key.startswith("intersection-"):
                    key = owners[seed_tree.nearest(sh.Point(points[0]))]
                decks.append(key)
            if kind == "pier":
                key = decks[arg[3]]
            if kind in STATIC:
                if kind == "slab" and arg in slabs:
                    continue
                if kind in ("car", "lamp") and crop.covers(pt):
                    # The traced street cars and lamps are already placed by
                    # Poplar. Listed lamps and fitted side-street cars can differ.
                    if (kind, round(pt.x, 2), round(pt.y, 2)) in existing:
                        continue
                add(key, cmd)
                continue
            # A short dash stays whole unless it meets the reviewed corridor.
            close = -1100 < pt.x < 740 and 120 < pt.y < 660
            if kind in ("WhitePaint", "YellowPaint") and not close:
                add(key, cmd)
                continue
            poly = sh.Polygon(points)
            if not poly.is_valid:
                poly = poly.buffer(0)
            if close:
                poly = poly.difference(UNDERPASS)
                if arg >= 1 or (kind == "YellowPaint" and arg == -1):
                    poly = poly.difference(crop)
                elif kind == "Asphalt" and arg == -2:
                    poly = poly.difference(fitted)
            if poly.area < 0.0001:
                continue
            if kind not in ("Asphalt", "Concrete", "RedPaver") or poly.area < 18:
                for pts in pieces(poly):
                    add(key, [kind, arg, pts])
                continue
            cuts = tree.query(poly, predicate="intersects")
            if len(cuts) == 1:
                for pts in pieces(poly):
                    add(keys[cuts[0]], [kind, arg, pts])
                continue
            for j in sorted(cuts):
                for pts in pieces(poly.intersection(tree.geometries[j])):
                    add(keys[j], [kind, arg, pts])

    existing = set()
    for path in [
        *(BASE.glob("*/geometry/mod.rs")),
        *(ROOT / "intersections" / SCOPE).glob("*/geometry/mod.rs"),
    ]:
        for kind, x, z in re.findall(
            r"s\.(car|lamp)\(\[([\d.-]+), ([\d.-]+)\]", path.read_text()
        ):
            existing.add((kind, round(float(x), 2), round(float(z), 2)))
    batch = []
    for command in source():
        batch.append(command)
        if len(batch) == 10000:
            draw(batch)
            batch = []
    if batch:
        draw(batch)
    print("Source features", stats, flush=True)
    consolidate(groups)
    return groups, stats


def consolidate(groups):
    """Keep accessories and tiny cut remnants with a usable street surface."""

    def area(points):
        return (
            abs(
                sum(
                    a[0] * b[1] - b[0] * a[1]
                    for a, b in zip(points, points[1:] + points[:1])
                )
            )
            / 2
        )

    refs = []
    owners = []
    fragments = []
    for key, cmds in sorted(groups.items()):
        paving = [points for op, _, points in cmds if op == "Asphalt"]
        decks = [points for op, _, points in cmds if op == "bridge"]
        if not decks and sum(map(area, paving)) < 1:
            fragments.append(key)
        else:
            for pts in paving + decks:
                refs.append(
                    (
                        sum(x for x, _ in pts) / len(pts),
                        sum(z for _, z in pts) / len(pts),
                    )
                )
                owners.append(key)
    tree = sh.STRtree(sh.points(refs))
    for key in fragments:
        for cmd in groups.pop(key):
            groups[owners[tree.nearest(sh.Point(cmd[2][0]))]].append(cmd)


def write(out, groups, stats, edges, nodes, ways, inputs):
    folders = defaultdict(list)
    index = {}
    way_ids = list(ways)
    lines = sh.STRtree([geometry(w["centerline_game_xz"]) for w in ways.values()])
    needed = set()
    for key, cmds in sorted(groups.items()):
        kind, number, *suffix = key.split("-")
        if number == "osm":
            ident = int(suffix[0])
            if ident in COVERED:
                assert ways[ident]["tags"].get("covered") == "yes"
                continue
            name = ways[ident]["tags"].get("name", f"OSM way {ident}")
            meta = dict(osm_way_ids=[ident])
        elif kind == "intersection":
            meta = nodes[int(number)].copy()
            name = " / ".join(meta["streets"]) or key
        else:
            meta = edges[int(number)].copy()
            name = meta["fullname"] or key
            line = geometry(meta["centerline_game_xz"])
            # A proximity crosswalk, not a claim of shared endpoint identity.
            pts = np.asarray(samples(line, 8))
            near = lines.nearest(pts)
            meta["osm_way_ids"] = sorted(
                {
                    way_ids[i]
                    for i, d in zip(near, sh.distance(pts, lines.geometries[near]))
                    if d <= 12
                }
            )
        needed.update(meta.get("osm_way_ids", []))
        pts = np.asarray([p for _, _, points in cmds for p in points])
        at = (pts.min(axis=0) + pts.max(axis=0)) / 2
        x, z = np.floor(at / SIZE).astype(int)
        tile = f"streets-x{x}-z{z}"
        origin = [round(float(v), 2) for v in at]
        index[key] = dict(name=name, tile=tile, origin_game_xz=origin, **meta)
        folders[kind, tile].append([key, *sorted(cmds, key=compact)])
    for (kind, tile), items in sorted(folders.items()):
        path = out / (kind + "s") / SCOPE / "network" / (tile + ".jsonl")
        path.parent.mkdir(exist_ok=True, parents=True)
        path.write_text("".join(compact(item) + "\n" for item in items))
    dest = out / "roads" / SCOPE
    (dest / "network.json").write_text(
        compact(
            dict(
                schema="mft-network/1",
                game_commit=COMMIT,
                tile_size_m=SIZE,
                source_counts=stats,
                sources={p.name: sha256(p.read_bytes()).hexdigest() for p in inputs},
                assets=index,
            )
        )
        + "\n"
    )
    (dest / "ways.json").write_text(
        compact({i: ways[i] for i in sorted(needed)}) + "\n"
    )
    print(f"{len(index)} assets, {len(needed)} OSM ways", flush=True)


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    for key in ["edges", "osm", "out"]:
        cli.add_argument("--" + key, type=Path, required=True)
    cli.add_argument(
        "--plan", type=Path, help="Use previously extracted Rust plan for review"
    )
    args = cli.parse_args()
    if args.out.exists() and any(args.out.iterdir()):
        raise ValueError("Use an empty directory")
    with TemporaryDirectory() as tmp:
        plan = args.plan or Path(tmp) / "plan.jsonl"
        if not args.plan:
            with plan.open("wb") as stream:
                subprocess.run(
                    [
                        "cargo",
                        "run",
                        "--release",
                        "--locked",
                        "--manifest-path",
                        RUST / "Cargo.toml",
                        "--",
                        "--street-plan",
                    ],
                    stdout=stream,
                    check=True,
                )
        refs = references(args.edges, args.osm)
        groups, stats = split(plan, partition(*refs))
        write(args.out, groups, stats, *refs, [args.edges, args.osm])


if __name__ == "__main__":
    main()
