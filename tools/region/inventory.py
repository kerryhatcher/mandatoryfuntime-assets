"""Reconcile map outlines with authored assets. Normal builds use only pinned inputs."""

import argparse
import json
import math
import subprocess
import sys
from collections import Counter, defaultdict
from hashlib import sha256
from pathlib import Path

import numpy as np
import shapely as sh
from shapely.affinity import affine_transform

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from terrain import GAME_TO_WGS

SCOPE = "us/ga/bibb"
PARCELS = ROOT / "parcels" / SCOPE
RUST = ROOT / "tools/exteriors/rust"
MAP = RUST / "data/map"
COMMIT = "decc4d67ec81fd87c8cdf830ba04ffa2431d54a7"
LAYERS = ("buildings", "landcover")
PILOT = ((-1, 0), (0, 0), (-1, -1), (0, -1))
CLASSES = {
    "building": {"flat", "hipped", "house", "church", "tower", "dome"},
    "area": {"grass", "wood", "park", "lot", "water", "pool", "paved", "dirt"},
}
CREDITS = "Kerry Hatcher (MIT), OpenStreetMap contributors and Microsoft building footprints (ODbL 1.0), USGS elevations and Macon-Bibb County GIS"


def binary():
    subprocess.run(
        [
            "cargo",
            "build",
            "--quiet",
            "--locked",
            "--release",
            "--manifest-path",
            str(RUST / "Cargo.toml"),
        ],
        check=True,
    )
    return RUST / "target/release/mft-exteriors"


def compact(obj):
    return json.dumps(obj, allow_nan=False, separators=(",", ":"))


def tile_name(layer, x, z):
    return f"{layer}-x{x}-z{z}"


def owner(bounds):
    a, b, c, d = bounds
    return math.floor((a + c) / 2000), math.floor((b + d) / 2000)


def square(x, z):
    return sh.box(
        max(-10250, x * 1000),
        max(-10250, z * 1000),
        min(10250, (x + 1) * 1000),
        min(10250, (z + 1) * 1000),
    )


def source_hashes():
    return {
        p.name: sha256(p.read_bytes()).hexdigest() for p in sorted(MAP.glob("*.txt"))
    }


def source_rows():
    for path in sorted(MAP.glob("*.txt")):
        for line, text in enumerate(path.read_text().splitlines(), 1):
            t = text.split()
            if t and t[0] in CLASSES:
                yield path.name, line, text


def decode(text):
    t = text.split()
    shape = t[0]
    kind = t[3 if shape == "building" else 1]
    if kind not in CLASSES[shape]:
        raise ValueError(f"Unexpected {shape} class {kind}")
    pts = list(map(float, t[4 if shape == "building" else 2 :]))
    if (
        len(pts) % 2
        or len(pts) < 6
        or any(not math.isfinite(x) or abs(x) > 10250 for x in pts)
    ):
        raise ValueError("Invalid coordinates")
    return kind, list(zip(pts[::2], pts[1::2]))


def same_points(raw, fitted):
    return np.array_equal(np.asarray(raw, dtype=np.float32), fitted)


def feature_id(text, occurrence):
    prefix = "building" if text.startswith("building ") else "cover"
    key = sha256(text.encode()).hexdigest()[:16]
    return f"{prefix}-{key}" + (f"-{occurrence}" if occurrence else "")


def inventory(rows):
    modules = {}
    for f in PARCELS.glob("*/manifest.json"):
        meta = json.loads(f.read_bytes())
        if "module" in meta:
            modules[meta["module"]] = f.parent.name
    court = json.loads((PARCELS / "Q074-0171/courtyard.json").read_bytes())
    anchors = [
        ("Q073-0248", "civic", (-845, 505)),
        ("Q073-0606", "civic", (-1000, 400)),
        ("Q073-0606", "garage", (-1041.1, 464.8)),
        ("Q074-0171", "demolished", court["omit_map_building_at_game_xz"]),
    ]
    tanks = json.loads((Path(__file__).with_name("tank-exclusions.json")).read_bytes())
    anchors.extend((None, "tank", p) for p in tanks["centers"])
    sites = {}
    for key in ["site-att-georgia-ave", "R073-0283"]:
        g = json.loads((PARCELS / key / "site-boundary.geojson").read_bytes())[
            "geometry"
        ]
        sites[key] = affine_transform(sh.geometry.shape(g), (~GAME_TO_WGS).to_shapely())
    parsed = {}
    for line in rows:
        num, tile, i, pts, own, replaced = json.loads(line)
        if num in parsed:
            raise ValueError("Repeated building ordinal")
        parsed[num] = (tile, i, pts, own, replaced)
    features = []
    counts = Counter()
    n = 0
    for file, line, text in source_rows():
        kind, raw = decode(text)
        fid = feature_id(text, counts[text])
        counts[text] += 1
        rec = dict(id=fid, src=[file, line], kind=kind)
        pts = raw
        if text.startswith("building"):
            tile, i, pts, own, replaced = parsed.pop(n)
            n += 1
            if not same_points(raw[0], pts[0]):
                raise ValueError(f"Map source ordering mismatch at {file}:{line}")
            rec.update(
                native=[*tile, i],
                height=float(text.split()[1]),
                rise=float(text.split()[2]),
            )
            if not same_points(raw, pts):
                rec["fit"] = pts
            else:
                pts = raw
            if own:
                rec.update(owner=modules[own[0]], reason=own[1])
            elif replaced:
                rec["reason"] = "raised"
        poly = sh.Polygon(pts)
        if not poly.is_valid or not poly.exterior.is_ccw or poly.area <= 0:
            raise ValueError(fid)
        if "native" in rec and "owner" not in rec and kind != "tower":
            for key, reason, (x, z) in anchors:
                if sh.contains_xy(poly, x, z):
                    rec.update(reason=reason)
                    if key:
                        rec["owner"] = key
                    break
            for key, site in sites.items():
                if (
                    poly.intersects(site)
                    and poly.intersection(site).area > poly.area * 0.65
                ):
                    rec.update(owner=key, reason="site")
        if counts[text] > 1:
            rec.update(reason="duplicate", other=feature_id(text, 0))
        features.append((rec, poly, owner(poly.bounds)))
    if parsed:
        raise ValueError("Extra Rust input")
    buildings = [
        (r, p, t)
        for r, p, t in features
        if "native" in r and r["kind"] != "tower" and r.get("reason") != "duplicate"
    ]
    tree = sh.STRtree([p for _, p, _ in buildings])
    for r, p, t in features:
        if r["kind"] == "tower":
            matches = [
                buildings[i]
                for i in tree.query(p.representative_point(), predicate="within")
            ]
            if matches:
                parent, _, t = max(
                    matches, key=lambda item: item[1].intersection(p).area
                )
                r["parent"] = parent["id"]
                if "reason" in parent:
                    r["reason"] = "raised"
                    if "owner" in parent:
                        r["owner"] = parent["owner"]
        yield tile_name("buildings" if "native" in r else "landcover", *t), r


def files(rows):
    tiles = defaultdict(list)
    for name, r in inventory(rows):
        tiles[name].append(r)
    # Include native squares with no mapped polygons. The ground is continuous.
    for x in range(-11, 11):
        for z in range(-11, 11):
            tiles.setdefault(tile_name("landcover", x, z), [])
    for layer in LAYERS:
        scope = Path(layer) / SCOPE
        index = dict(
            schema="mft-region/1",
            game_commit=COMMIT,
            tile_size_m=1000,
            credits=CREDITS,
            sources=source_hashes(),
            tiles={},
        )
        for name, records in sorted(tiles.items()):
            if not name.startswith(layer + "-"):
                continue
            data = "".join(
                compact(r) + "\n" for r in sorted(records, key=lambda r: r["id"])
            ).encode()
            active = sum("reason" not in r for r in records)
            index["tiles"][name] = dict(
                records=len(records), active=active, sha256=sha256(data).hexdigest()
            )
            if data:
                yield scope / "tiles" / (name + ".jsonl"), data
        yield scope / "index.json", (json.dumps(index, indent=2) + "\n").encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--stage", type=Path)
    args = parser.parse_args()
    rows = subprocess.check_output([binary(), "--region", "inventory"]).splitlines()
    for path, data in files(rows):
        if args.check:
            if not (ROOT / path).exists() or (ROOT / path).read_bytes() != data:
                raise ValueError(f"Stale inventory: {path}")
        else:
            dest = args.stage / path
            dest.parent.mkdir(exist_ok=True, parents=True)
            dest.write_bytes(data)
    print(
        "Regional inventory verified"
        if args.check
        else f"Staged inventories in {args.stage}"
    )


if __name__ == "__main__":
    main()
