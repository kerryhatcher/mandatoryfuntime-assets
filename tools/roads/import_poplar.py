"""Rebuild the reviewed corridor from local TIGER, OSM and game sources.

This is an authoring tool. Normal builds only read the checked-in recipes.
Run in an empty staging directory and review changes before replacing edits.
"""

import argparse
from collections import defaultdict
from hashlib import sha256
from itertools import groupby
import json
import math
from pathlib import Path
import subprocess

import fiona
from shapely import (
    LineString,
    Point,
    Polygon,
    box,
    get_parts,
    orient_polygons,
    union_all,
)
from shapely.ops import substring

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "tools/exteriors/rust/data"
SCOPE = "us/ga/bibb"
COMMIT = "4efa1650847b3f1777ecf293fd1416aa99fdca5e"
CREDITS = (
    "Kerry Hatcher (MIT), Macon-Bibb County GIS, USGS, "
    "U.S. Census Bureau TIGER/Line 2025, © OpenStreetMap contributors (ODbL 1.0)"
)
# Each cut is a surveyed game-space limit, in metres. Intersections own the
# crossings and stop bars. An adjacent pair of TLIDs runs north/south of the median.
# The short Cotton and Broadway links join the divided and undivided sections.
SECTIONS = [
    (-882, 13218318),
    (-794, 81061810),
    (-769, 13218322),
    (-602, 81061829),
    (-586, 13218333),
    (-522, 81061874),
    (-489, 13218361),
    (-438, 81062762),
    (-426, 13218890),
    (-403, 81062763),
    (-382, 13218891),
    (-344, 81062765),
    (-318, 13218892),
    (-247, 81062780),
    (-234, 13218900),
    (-220, 81062792),
    (
        -185,
        [
            (322, 13224653),
            (325, 81082525),
            (331, 13218905),
            (335, 81082116),
            (370, 13224427),
        ],
    ),
    (-164, (81085782, 81062794)),
    (-134, (13224654, 13218906)),
    (-62, (81085785, 81062830)),
    (-45, (13225452, 13218926)),
    (10, (81085786, 81062834)),
    (34, (13225453, 13218928)),
    (104, (81085784, 81062867)),
    (121, (13225475, 13218937)),
    (171, (81085915, 81062871)),
    (190, (13225492, 13218948)),
    (204, (81085834, 81084193)),
    (222, (13226223, 13225494)),
    (280, (81085925, 81084192)),
    (298, (13225495, 13218992)),
    (356, (81085924, 81062956)),
    (
        387,
        [
            (318, 13225496),
            (324, 81084197),
            (332, 13224431),
            (337, 81082120),
            (370, 13218994),
        ],
    ),
    (448, 81062968),
    (463, 13219000),
    (539, 81062969),
    (564, 13219001),
]

# OSM ways by corresponding TIGER edge. These are spatial overlaps, not a
# declaration that the two networks share endpoints or travel directions.
WAYS = {
    **{i: [9033511] for i in (81061810, 81061829, 81061874, 81062762)},
    81062763: [9034488],
    81062765: [9034488],
    81062780: [532092869, 151298236, 327711292],
    81062792: [151298236, 327711292],
    81085782: [532092872],
    81062794: [532092871],
    81085785: [375715905, 532092866],
    81062830: [532092865],
    81085786: [532092866],
    81062834: [532092865, 532092864],
    81085784: [532092867, 532092860],
    81062867: [532092863],
    81085915: [532092860],
    81062871: [532092863, 1301689387],
    81085834: [1301689386],
    81084193: [1301689388],
    81085925: [532092859, 9034490],
    81084192: [327711291],
    81085924: [9034490],
    81062956: [327711291, 532092856],
    81084197: [532092852],
    81082120: [532092853],
    81062968: [282407476],
    81062969: [282407476, 151299762],
    # Cotton is a single TIGER cross street through a split in OSM.
    81082525: [327711292, 532092872],
    81082116: [151298236, 532092871],
}


def zones():
    left = -925
    for right, group in SECTIONS:
        if isinstance(group, tuple):
            group = [(326, group[0]), (370, group[1])]
        if isinstance(group, int):
            group = [(500, group)]
        top = 285
        for bottom, key in group:
            yield key, box(left, top, right, bottom)
            top = bottom
        left = right


def xz(lon, lat):
    # Forward transform paired with tools/exteriors/export.py::bounds.
    a = (lon + 83.62823370) * 111320 * math.cos(math.radians(32.8372))
    b = (lat - 32.83779450) * 110900
    return [
        round(a * 0.81423298 - b * 0.58053824 + 3.1, 3),
        round(-a * 0.58053824 - b * 0.81423298 - 3.1, 3),
    ]


def tiger(path):
    edges, nodes, streets = {}, {}, defaultdict(set)
    with fiona.open("zip://" + str(path.resolve())) as data:
        for feature in data:
            p = feature.properties
            if p["ROADFLG"] != "Y":
                continue
            key, a, b = p["TLID"], p["TNIDF"], p["TNIDT"]
            if p["FULLNAME"]:
                streets[a].add(p["FULLNAME"])
                streets[b].add(p["FULLNAME"])
            if key not in WAYS:
                continue
            line = [xz(*p) for p in feature.geometry.coordinates]
            nodes[a], nodes[b] = line[0], line[-1]
            edges[key] = dict(
                tlid=key,
                tnidf=a,
                tnidt=b,
                fullname=p["FULLNAME"],
                mtfcc=p["MTFCC"],
                centerline_game_xz=line,
                osm_way_ids=WAYS[key],
            )
    assert set(edges) == set(WAYS)
    assert set(nodes) | set(edges) == dict(zones()).keys()
    for key, point in nodes.items():
        yield key, dict(
            tnid=key,
            point_game_xz=point,
            streets=sorted(streets[key]),
            incident_tlids=sorted(
                i for i, e in edges.items() if key in (e["tnidf"], e["tnidt"])
            ),
        )
    yield from edges.items()


def coordinates(words):
    values = list(map(float, words))
    return list(zip(values[::2], values[1::2], strict=True))


def records(path):
    for line in path.read_text().splitlines():
        if line and not line.startswith("#"):
            yield line.split()


def features(game):
    # The untraced stretch uses the game's fitted map width and centreline.
    # Clip side streets to the immediate approach at Orange and Spring.
    avenue = []
    widths = set()
    for words in records(DATA / "map/x-2500_z0.txt"):
        if words[0] != "road":
            continue
        line = LineString(coordinates(words[4:]))
        if words[4:6] in (["-750.0", "428.4"], ["-512.0", "333.3"]):
            avenue.append(line)
            widths.add(float(words[1]))
        elif words[4:6] in (["-781.2", "432.4"], ["-515.3", "334.9"]):
            yield "Asphalt", -2, substring(line, 0, 16).buffer(
                float(words[1]) / 2, cap_style="flat"
            )
    assert len(avenue) == 2 and len(widths) == 1
    avenue = LineString(list(avenue[1].coords) + list(avenue[0].coords)[1:])
    yield "Asphalt", -2, avenue.buffer(
        widths.pop() / 2, cap_style="square", join_style="mitre"
    )
    for side in (-0.13, 0.13):
        stripe = avenue.offset_curve(side).difference(Point(-781.2, 432.4).buffer(7))
        yield "YellowPaint", -1, stripe.buffer(0.05, cap_style="flat")
    for tile in ("x-2500_z0", "x0_z0"):
        for words in records(game / f"src/world/streets/{tile}.txt"):
            kind = words[0]
            if kind == "surface":
                yield words[1], int(words[2]), Polygon(coordinates(words[3:])).buffer(0)
            elif kind == "stripe":
                line = LineString(coordinates(words[3:]))
                yield words[1], 5, line.buffer(
                    float(words[2]) / 2, cap_style="flat", join_style="mitre"
                )
            elif kind in ("car", "lamp"):
                yield kind, words, Point(*map(float, words[-2:]))
    for words in records(game / "data/street-devices.txt"):
        yield "device", words, Point(float(words[1]), float(words[2]))


def footprint():
    # The divided blocks include median landscaping. The adjacent buildings
    # and the continuation beyond Fifth are outside the street right of way.
    return union_all(
        [
            box(-925, 428, -882, 481),
            LineString(
                [
                    (-904, 454),
                    (-809, 433),
                    (-781, 432),
                    (-688, 415),
                    (-668, 408),
                    (-505, 330),
                ]
            ).buffer(14),
            box(-795, 420, -768, 448),
            box(-523, 309, -485, 351),
            LineString(
                [
                    (-506, 329),
                    (-468, 312),
                    (-435, 309),
                    (-395, 313),
                    (-360, 325),
                    (-330, 327),
                ]
            ).buffer(14),
            box(-412, 306, -326, 339),
            box(-346, 307, -315, 347),
            box(-330, 312, -223, 344),
            box(-249, 308, -180, 355),
            box(-185, 297, 390, 358),
            box(380, 312, 564, 343),
            box(536, 307, 564, 349),
        ]
    )


def prepare(game):
    own = dict(zones())
    entries = defaultdict(list)
    crop = footprint()

    def owner(point):
        return next((key for key, area in own.items() if area.covers(point)), None)

    all_features = list(features(game))
    unlit = [
        p for kind, data, p in all_features if kind == "device" and data[0] == "unlit"
    ]
    posts = {
        (p.x, p.y)
        for kind, data, p in all_features
        if kind == "device"
        and data[0] in {"pole", "light", "mast"}
        and crop.covers(p)
        and owner(p)
    }
    for kind, data, shape in all_features:
        if not crop.intersects(shape):
            continue
        if isinstance(shape, Point):
            key = owner(shape)
            if key is None:
                continue
            pos = f"[{shape.x}, {shape.y}]"
            if kind == "lamp":
                if not any(shape.distance(p) < 0.5 for p in unlit):
                    entries[key].append(f"s.lamp({pos});")
            elif kind == "car":
                entries[key].append(f"s.car({pos}, {float(data[1])});")
            elif data[0] != "unlit" and "mount=lamp" not in data:
                # The county lamp list belongs to the network importer. Keep
                # lamp-mounted devices with their posts, even inside the crop.
                # Do not leave a dangling wire to a pole outside this corridor.
                if (
                    data[0] == "wire"
                    and not {(shape.x, shape.y), tuple(map(float, data[3:5]))} <= posts
                ):
                    continue
                entries[key].append(
                    f"s.device({json.dumps(' '.join(data),ensure_ascii=False)});"
                )
            continue
        clipped = shape.intersection(crop)
        for key, area in own.items():
            if not area.intersects(clipped):
                continue
            for part in get_parts(clipped.intersection(area)):
                if part.area < 0.0005:
                    continue
                assert not part.interiors
                points = [
                    [round(x, 4), round(z, 4)]
                    for x, z in list(orient_polygons(part).exterior.coords)[:-1]
                ]
                entries[key].append(f"s.paint(Mat::{kind}, &{points}, {data});")

    # Part numbering follows world/pavements.rs::read, including row breaks.
    last = None
    index = 0
    slabs = defaultdict(list)
    for words in records(DATA / "pavements/washington-avenue.txt"):
        if words[0] == "walk":
            last = None
            continue
        point = Point(float(words[1]), float(words[2]))
        if last is not None:
            mid = LineString([last, point]).centroid
            key = owner(mid)
            if key and crop.covers(mid):
                slabs[key].append(index)
            index += 1
        last = None if "end" in words else point
    for key, indices in slabs.items():
        for _, run in groupby(enumerate(indices), lambda pair: pair[1] - pair[0]):
            section = [i for _, i in run]
            entries[key].append(
                f"world::pavements::draw_section(s, {section[0]}, {section[-1]+1});"
            )
    return entries


def write(path, value):
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n")


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    for arg in ("game", "edges", "osm", "out"):
        cli.add_argument("--" + arg, type=Path, required=True)
    args = cli.parse_args()
    if (
        subprocess.check_output(
            ["git", "-C", args.game, "rev-parse", "HEAD"], text=True
        ).strip()
        != COMMIT
    ):
        raise ValueError(f"Expected game snapshot {COMMIT}")
    if args.out.exists() and any(args.out.iterdir()):
        raise ValueError("Use an empty staging directory")
    entries = prepare(args.game)
    graph = dict(tiger(args.edges))
    osm = json.loads(args.osm.read_text())
    ids = {i for group in WAYS.values() for i in group}
    coords = {
        node["id"]: xz(node["lon"], node["lat"])
        for node in osm["elements"]
        if node["type"] == "node"
    }
    ways = {
        way["id"]: dict(
            tags=way["tags"],
            node_ids=way["nodes"],
            centerline_game_xz=[coords[n] for n in way["nodes"]],
        )
        for way in osm["elements"]
        if way["type"] == "way" and way["id"] in ids
    }
    assert ways.keys() == ids
    names = {k: " / ".join(v["streets"]) for k, v in graph.items() if "tnid" in v}
    for key, _ in zones():
        feature = graph[key]
        kind = "road" if key in WAYS else "intersection"
        if kind == "road":
            a, b = feature["tnidf"], feature["tnidt"]
            name = feature["fullname"]
            cross = [
                next((v for v in graph[n]["streets"] if v != name), str(n))
                for n in (a, b)
            ]
            if cross[0] == cross[1]:
                label = f"{name} · {cross[0]} connector {key}"
            else:
                label = f"{name} · {cross[0]} to {cross[1]}"
            centre = LineString(feature["centerline_game_xz"]).centroid
        else:
            label = names[key]
            centre = Point(feature["point_game_xz"])
        pack = args.out / f"{kind}s" / SCOPE / str(key)
        (pack / "geometry").mkdir(parents=True)
        module = f"{kind}-{key}"
        write(
            pack / "manifest.json",
            dict(
                id=f"{SCOPE}/{kind}s/{key}",
                kind=kind,
                module=module,
                name=label,
                version="0.1.0",
                origin_game_xz=[round(centre.x, 2), round(centre.y, 2)],
                game_commit=COMMIT,
                credits=CREDITS,
                **feature,
            ),
        )
        assert entries[key], key
        source = (
            "use super::*;\n\n#[rustfmt::skip]\npub(super) fn build(s: &mut Scene) {\n"
        )
        source += "".join(f"    {line}\n" for line in entries[key]) + "}\n"
        (pack / "geometry/mod.rs").write_text(source)
        if kind == "road":
            note = (
                f"TIGER/Line edge {key} runs from node {a} to node {b}. "
                "The node order records Census geometry direction. See the corridor index for OSM travel directions."
            )
        else:
            note = (
                "This junction connects corridor edges "
                + ", ".join(map(str, feature["incident_tlids"]))
                + "."
            )
        (pack / "wiki.md").write_text(
            f"# {label}\n\n{note}\n\nPart of the Washington Avenue and Poplar Street corridor in Macon, Georgia.\n\n{CREDITS}.\n"
        )
    write(
        args.out / "roads" / SCOPE / "poplar.json",
        dict(
            id="poplar",
            start=13218318,
            end=13219001,
            origin_game_xz=[-180, 370],
            game_commit=COMMIT,
            sources={
                p.name: sha256(p.read_bytes()).hexdigest()
                for p in (args.edges, args.osm)
            },
            edges=sorted(WAYS),
            nodes=sorted(names),
            osm_base=osm["osm3s"]["timestamp_osm_base"],
            osm_ways={i: ways[i] for i in sorted(ids)},
        ),
    )


if __name__ == "__main__":
    main()
