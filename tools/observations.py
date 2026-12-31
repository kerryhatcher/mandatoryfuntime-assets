"""Package-local survey observations. Only the importer reads the game checkout."""

import itertools
import json
import math
import re
from collections import Counter
from hashlib import sha256
from pathlib import Path

from shapely.geometry import Polygon
from terrain import GAME_TO_WGS

ROOT = Path(__file__).resolve().parents[1]
SCOPE = "us/ga/bibb"
FAMILIES = ("parcels", "roads", "intersections", "places")
SOURCE = "observations.json"
LAYER = "observations.geojson"
INDEX = Path("observations") / "index.json"
LINES = {"culvert", "kerb", "gutter", "fence", "wall", "rail", "steps", "pipe", "slide"}
AREAS = {
    "vault",
    "cabinet",
    "pedestal",
    "pad-transformer",
    "hvac",
    "vent",
    "tank",
    "generator",
    "meter-set",
    "pump",
    "parking-space",
    "road-marking",
}
POINTS = {
    "manhole",
    "handhole",
    "valve",
    "fiber-loop",
    "meter",
    "inlet",
    "outfall",
    "hydrant",
    "fire-connection",
    "kerb-ramp",
    "street-light",
    "yard-light",
    "gate",
    "bollard",
    "parking-meter",
    "play-tower",
    "play-ladder",
    "bench",
    "table",
    "bin",
    "bike-rack",
    "bike-repair",
    "mailbox",
    "flagpole",
    "marker",
    "sculpture",
    "map-board",
    "park-sign",
    "planter",
    "vending-machine",
    "playground",
    "drinking-fountain",
    "fountain",
    "swing-set",
}
NUMERIC = {"wide", "long", "high", "tall", "within", "heads"}
TEXT = {"form", "use", "for", "make", "colour", "on"}
REVISION = "2925ef0a275a4cbcfa629482e34d468643c5a0de"


def compact(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False)


def owner_id(folder):
    family = folder.parents[3].name
    if family not in FAMILIES or folder.parent.parts[-3:] != tuple(SCOPE.split("/")):
        raise ValueError(f"Unknown package {folder}")
    suffix = folder.name if family == "parcels" else f"{family}/{folder.name}"
    return f"{SCOPE}/{suffix}"


def shape_type(kind, points):
    if kind not in LINES | POINTS | AREAS:
        raise ValueError(f"Unknown observation kind {kind}")
    if not points or any(
        len(p) != 2 or not all(math.isfinite(v) for v in p) for p in points
    ):
        raise ValueError(f"Invalid XZ coordinates for {kind}")
    if kind in LINES:
        if len(points) < 2 or any(a == b for a, b in itertools.pairwise(points)):
            raise ValueError(f"Invalid line for {kind}")
        return "LineString"  # A closed fence is still a line.
    if len(points) == 1:
        return "Point"
    if kind not in AREAS or len(points) < 4 or points[0] != points[-1]:
        raise ValueError(f"Invalid footprint for {kind}")
    return "Polygon"


def validate_equipment(row):
    kind = row["kind"]
    if (
        row.get("node") != row["id"]
        or row["known"] == "guess"
        or len(row["xz"]) != 1
        or kind not in {"hvac", "vent", "cabinet", "yard-light"}
        or (kind == "hvac" and row.get("on") not in {"ground", "roof"})
        or (kind == "vent" and row.get("on") != "roof")
        or (kind in {"cabinet", "yard-light"} and row.get("on", "ground") != "ground")
        or (kind == "yard-light" and row.get("heads") != 1)
        or any(row.get(key, 1) < 0.3 for key in ("wide", "long", "high", "tall"))
    ):
        raise ValueError(f"Unsupported equipment placement {row['id']}")


# The source inventory mixes third-party records with broadly shareable ones.
# Preserve the evidence and local decisions even where a position is withheld.
SHAREABLE = {"county-aerial", "usgs-lidar", "naip", "own-photo"}
REFERENCES = {
    "id",
    "kind",
    "known",
    "date",
    "basis",
    "line",
    "note_ref",
    "source_blob",
    "representation",
    "recipe",
    "node",
    "has_label",
}


def public_record(row):
    if row["basis"] and set(row["basis"]) <= SHAREABLE:
        return row
    return {k: row[k] for k in REFERENCES & row.keys()} | {"withheld": True}


def read(folder, *, revision=REVISION):
    path = folder / SOURCE
    if not path.exists():
        return []
    doc = json.loads(path.read_bytes())
    if (doc["schema"], doc["owner"], doc["revision"]) != (
        "mft-observations/1",
        owner_id(folder),
        revision,
    ):
        raise ValueError(f"Wrong observation header in {path}")
    rows = doc["records"]
    if not rows or len({r["id"] for r in rows}) != len(rows):
        raise ValueError(f"Empty or duplicate observation in {path}")
    for row in rows:
        if not re.fullmatch("mb-[0-9a-f]{10}", row["id"]):
            raise ValueError(f"Invalid observation ID in {path}")
        if public_record(row) != row:
            raise ValueError(f"Non-public survey details in {path}")
        if row.get("withheld"):
            if "xz" in row or row["representation"] == "generate":
                raise ValueError(f"Withheld geometry in {path}")
        else:
            shape_type(row["kind"], row["xz"])
        if row["known"] not in {"measured", "seen", "guess"} or not row["basis"]:
            raise ValueError(f"Missing evidence in {path}")
        if row["representation"] not in {
            "existing",
            "nearby",
            "review",
            "generate",
            "survey",
            "recipe",
        }:
            raise ValueError(f"Unknown representation in {path}")
        if ("recipe" in row) != (row["representation"] == "recipe") or (
            "recipe" in row
            and not re.fullmatch(r"geometry/(?:[\w-]+/)*[\w-]+\.rs", row["recipe"])
        ):
            raise ValueError(f"Invalid recipe reference in {path}")
        if ("node" in row) != (row["representation"] in {"existing", "generate"}):
            raise ValueError(f"Invalid model association in {path}")
        if any(not math.isfinite(row[k]) or row[k] <= 0 for k in NUMERIC & row.keys()):
            raise ValueError(f"Invalid dimensions in {path}")
        if "words" in row or "from" in row:
            raise ValueError(f"Private source metadata in {path}")
        if row["representation"] == "generate":
            if folder.parents[3].name != "parcels":
                raise ValueError(f"Expected an exterior parcel for {path}")
            validate_equipment(row)
    return rows


def geometry(row):
    if row.get("withheld"):
        return None
    points = row["xz"]
    kind = shape_type(row["kind"], points)
    coords = [GAME_TO_WGS @ tuple(p) for p in points]
    if kind == "Point":
        coords = coords[0]
    elif kind == "Polygon":
        polygon = Polygon(coords)
        if not Polygon(points).is_valid or not polygon.is_valid:
            raise ValueError(f"Invalid footprint for {row['id']}")
        # RFC 7946 writes exterior rings counterclockwise after projection.
        coords = [coords if polygon.exterior.is_ccw else coords[::-1]]
    return {"type": kind, "coordinates": coords}


def feature(owner, row):
    props = {k: v for k, v in row.items() if k not in {"xz", "id"}}
    props.update(owner=owner, revision=REVISION)
    return {
        "type": "Feature",
        "id": row["id"],
        "properties": props,
        "geometry": geometry(row),
    }


def layer(folder, nodes=None):
    rows = read(folder)
    if not rows:
        return None
    owner = owner_id(folder)
    if nodes is not None:
        missing = {row["node"] for row in rows if "node" in row} - set(nodes)
        if missing:
            raise ValueError(
                f"Missing observation geometry in {owner}: {sorted(missing)}"
            )
    features = [feature(owner, row) for row in rows]
    return (
        compact({"type": "FeatureCollection", "features": features}) + "\n"
    ).encode()


def write_layer(folder, dest, nodes=None):
    data = layer(folder, nodes)
    path = dest / LAYER
    if data is None:
        path.unlink(missing_ok=True)
    else:
        dest.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)


def packages(root=ROOT):
    for family in FAMILIES:
        for path in sorted((root / family / SCOPE).glob("*/" + SOURCE)):
            yield path.parent


def inventory(root=ROOT):
    seen = set()
    withheld = 0
    counts, modes, owners = Counter(), Counter(), {}
    digest = sha256()
    for folder in packages(root):
        owner = owner_id(folder)
        records = read(folder)
        for r in records:
            if r["id"] in seen:
                raise ValueError(f"Repeated observation {r['id']}")
            seen.add(r["id"])
            withheld += int(r.get("withheld", False))
            counts[r["kind"]] += 1
            modes[r["representation"]] += 1
        owners[owner] = len(records)
        digest.update(compact([owner, records]).encode())
    return {
        "revision": REVISION,
        "records": len(seen),
        "withheld": withheld,
        "kinds": dict(counts),
        "representations": dict(modes),
        "packages": owners,
        "sha256": digest.hexdigest(),
    }


def check_layer(folder, dest, nodes=None):
    """Do not silently ship an old GIS file with new geometry."""
    expected = layer(folder, nodes)
    path = dest / LAYER
    if (path.read_bytes() if path.exists() else None) != expected:
        raise ValueError(f"Re-export stale observations for {folder}")
    return [path] if expected else []


def export_all(root=ROOT, archive=None):
    """Export survey-only places too. No rendered scene is needed for this pass."""
    from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

    index = inventory(root)
    if index != json.loads((root / INDEX).read_bytes()):
        raise ValueError("Stale observation inventory")
    files = {}
    for folder in packages(root):
        family = folder.parents[3].name
        key = folder.name
        nodes = set()
        if family == "parcels":
            meta = json.loads((folder / "parcel-index.json").read_bytes())
            nodes = {node["id"] for node in meta["nodes"]}
            rel = "" if key == "Q073-0648" else key
        else:
            rel = f"{family}/{key}"
        dest = root / "target/gis" / rel
        if archive:
            files[f"{owner_id(folder)}/{LAYER}"] = layer(folder, nodes)
        else:
            write_layer(folder, dest, nodes)
    if archive:
        with ZipFile(archive, "w") as bundle:
            files["index.json"] = (root / INDEX).read_bytes()
            files["LICENSE"] = (root / "LICENSE").read_bytes()
            for name, data in sorted(files.items()):
                bundle.writestr(ZipInfo(name), data, ZIP_DEFLATED)
    print(
        f"Exported {index['records']} observations in {len(index['packages'])} GIS layers"
    )


if __name__ == "__main__":
    export_all()
