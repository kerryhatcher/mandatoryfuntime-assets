"""Stage the reviewed Terminal Station track recipes from the pinned exterior inputs."""

import argparse
import json
import math
from collections import defaultdict
from hashlib import sha256
from itertools import accumulate, groupby, pairwise
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "tools/exteriors/rust/data"
COMMIT = "4efa1650847b3f1777ecf293fd1416aa99fdca5e"
BASE = ROOT / "railroads/us/ga/bibb"

# Ordered endpoints, in game XZ metres. The station uses the historical
# numbering in R073-0399/geometry/yard.rs. Only 4, 7 and 8 cross Poplar.
TRACKS = {
    1: (635.01, -150, 614.2, 312),
    2: (636.57, -125, 622.6, 312),
    3: (637.18, -110, 627.2, 312),
    4: (627.2, -198.90, 636.66, 312.91),
    5: (641.4, -110, 640, 296),
    6: (641.85, -100, 648.2, 312),
    7: (641.81, -179.01, 655.93, 312.48),
    8: (652.5, -5, 660.27, 312.49),
}
SOUTH = {
    4: (636.57, 339.29, 653.1, 500),
    7: (657.47, 339.66, 700.4, 500),
    8: (662.31, 339.72, 705.8, 500),
}
DECKS = {
    "walnut-west": (619.20, -226.43, 627.17, -198.94),
    "walnut-middle": (631.52, -200.01, 623.31, -226.86),
    "walnut-east": (642.93, -191.67, 651.85, -225.99),
    "poplar-4": (634.83, 339.29, 635.19, 312.91),
    "poplar-7": (653.76, 312.48, 656.03, 339.66),
    "poplar-8": (660.22, 339.72, 658.63, 312.49),
}


def points(values, width):
    return list(zip(*[iter(values)] * width, strict=True))


def ends(line):
    return (*line[0][::2], *line[-1][::2])


def fractions(line):
    distances = list(
        accumulate((math.dist(a, b) for a, b in pairwise(line)), initial=0)
    )
    return [d / distances[-1] for d in distances]


def shift_deck(line, way):
    """Game map.rs::shift_deck retains heights by fractional distance in XZ."""
    old = fractions([p[::2] for p in line])
    result = []
    i = 0
    for (x, z), t in zip(way, fractions(way), strict=True):
        while i + 2 < len(old) and old[i + 1] <= t:
            i += 1
        u = (t - old[i]) / (old[i + 1] - old[i])
        result.append((x, round(line[i][1] * (1 - u) + line[i + 1][1] * u, 6), z))
    return result


def one(records, key):
    if len(records.get(key, ())) != 1:
        raise ValueError(f"Expected one source for {key}")
    return records[key][0]


def sections(data):
    tracks, shifts, bridges = defaultdict(list), defaultdict(list), defaultdict(list)
    lifted = set()
    for row in (data / "track-fixes.txt").read_text().splitlines():
        kind, *rest = row.split()
        if kind == "track":
            line = points(list(map(float, rest)), 3)
            tracks[ends(line)].append(line)
        elif kind == "deck":
            shifts[tuple(map(float, rest[:4]))].append(
                points(list(map(float, rest[4:])), 2)
            )
        elif kind == "lifted":
            lifted.add(tuple(map(float, rest)))
    current = None
    for row in (data / "bridges.txt").read_text().splitlines():
        fields = row.split()
        if fields[0] == "bridge":
            current = None
            if fields[1] == "rail":
                line = points(list(map(float, fields[4:])), 3)
                current = {"width": float(fields[2]), "xyz": line, "piers": []}
                bridges[ends(line)].append(current)
        elif fields[0] == "pier" and current is not None:
            current["piers"].append(list(map(float, fields[1:])))

    # Same breakpoints as map.rs::correct_tracks. Keep the source point at
    # each join in both sections so either side builds independently.
    for number, key in TRACKS.items():
        line = one(tracks, key)
        groups = groupby(
            pairwise(line), lambda ab: math.floor((ab[0][2] + ab[1][2]) / 500)
        )
        for suffix, (band, pairs) in zip(
            ("-north", "", "-approach"), groups, strict=True
        ):
            pairs = list(pairs)
            piece = [pairs[0][0]] + [b for _, b in pairs]
            yield (
                f"terminal-{number}{suffix}",
                key,
                {"xyz": piece, "passage": band == 0 and number <= 5},
            )
    for number, key in SOUTH.items():
        yield f"terminal-{number}-south", key, {"xyz": one(tracks, key)}
    for name, key in [
        ("walnut-branch", (631.76, -197.9, 640.61, -128)),
        ("walnut-link", (641.81, -179.01, 643.88, -191.84)),
    ]:
        yield name, key, {"xyz": one(tracks, key)}
    for name, key in DECKS.items():
        if key in lifted:
            raise ValueError(f"Removed bridge {key}")
        deck = one(bridges, key)
        if name != "walnut-west":
            deck["xyz"] = shift_deck(deck["xyz"], one(shifts, key))
        deck["supported"] = name.startswith("poplar-")
        # The deck profiles stop inside the terrain cut at Poplar (Z 340).
        # Keep the survey intact and carry the rails onto the graded bank.
        # A short overlap also closes the west Walnut gap at the first turnout.
        if deck["supported"] or name == "walnut-west":
            south = deck["supported"]
            approach = SOUTH[int(name[-1])] if south else TRACKS[4]
            a, b = one(tracks, approach)[:2]
            z = 340.2 if south else a[2] + 0.2
            t = (z - a[2]) / (b[2] - a[2])
            deck["landing_xz"] = [round(a[0] + t * (b[0] - a[0]), 6), z]
        yield name, key, deck


def stage(out, data=DATA):
    if out.exists() and any(out.iterdir()):
        raise ValueError("Stage into an empty directory")
    assets, tiles = {}, defaultdict(list)
    for name, key, recipe in sections(data):
        module = "rail-" + name
        line = recipe["xyz"]
        x, z = [round((a + b) / 2, 3) for a, b in zip(line[0][::2], line[-1][::2])]
        tile = f"rails-x{math.floor(x / 1000)}-z{math.floor(z / 1000)}"
        kind = "deck" if "width" in recipe else "ground"
        assets[module] = {
            "name": name.replace("-", " ").title(),
            "tile": tile,
            "kind": kind,
            "origin_game_xz": [x, z],
            "source_ends_xz": key,
        }
        tiles[tile].append(json.dumps([module, recipe], separators=(",", ":")))
    (out / "network").mkdir(parents=True)
    for tile, lines in tiles.items():
        (out / "network" / (tile + ".jsonl")).write_text(
            "\n".join(sorted(lines)) + "\n"
        )
    index = {
        "schema": "mft-railroads/1",
        "game_commit": COMMIT,
        "tile_size_m": 1000,
        "sources": {
            f: sha256((data / f).read_bytes()).hexdigest()
            for f in ("bridges.txt", "track-fixes.txt")
        },
        "assets": assets,
    }
    (out / "network.json").write_text(json.dumps(index, indent=2) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    stage(parser.parse_args().out)
