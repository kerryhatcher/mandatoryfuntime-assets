"""Rebuild reviewed observations from a pinned, read-only Git tree."""

import argparse
import io
import json
import math
import re
import subprocess
import tarfile
from collections import defaultdict
from hashlib import sha256
from pathlib import Path

import observations as obs


def parse(line, blob, number):
    kind, *words = line.split()
    numbers, tags = [], {}
    for word in words:
        if "=" not in word:
            numbers.append(float(word))
            continue
        key, value = word.split("=", 1)
        if key in tags or not value:
            raise ValueError(f"Repeated or empty {key}")
        tags[key] = value
    points = [list(pair) for pair in zip(numbers[::2], numbers[1::2], strict=True)]
    obs.shape_type(kind, points)
    note = tags.pop("from")
    row = {
        "id": tags.pop("id"),
        "kind": kind,
        "xz": points,
        "known": tags.pop("known"),
        "date": tags.pop("date"),
        "basis": tags.pop("basis").split(","),
        "source_blob": blob,
        "line": number,
        "note_ref": sha256(note.encode()).hexdigest(),
    }
    # The original inscription and research filenames stay in the source tree.
    if "words" in tags:
        tags.pop("words")
        row["has_label"] = True
    for k, v in tags.items():
        if k in obs.NUMERIC:
            if not 0 < float(v) < float("inf"):
                raise ValueError(f"Invalid dimension {k}")
            row[k] = float(v)
        elif k in obs.TEXT:
            row[k] = v
        else:
            raise ValueError(f"Unsupported attribute {k}")
    return row


def source_rows(repo):
    def git(*args):
        return subprocess.check_output(["git", "-C", repo, *args])

    base = "data/infrastructure"
    files = {}
    for entry in git("ls-tree", "-r", obs.REVISION, base).decode().splitlines():
        meta, name = entry.split("\t")
        if name.endswith(".txt"):
            files[name] = meta.split()[2]
    archive = git("archive", obs.REVISION, base)
    result = {}
    with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
        for name, blob in files.items():
            lines = tar.extractfile(name).read().decode().splitlines()
            for number, text in enumerate(lines, 1):
                if not text.strip() or text.lstrip().startswith("#"):
                    continue
                row = parse(text, blob, number)
                if row["id"] in result:
                    raise ValueError(f"Duplicate source ID {row['id']}")
                result[row["id"]] = row
    return result


# Match a whole literal path in a single array, never independent endpoints.
# Coordinates identify a place to inspect, not the type of object at that point.
PAIR = re.compile(
    r"(?:\[|\b(?:Vec2::new|vec2)\()\s*(-?\d+\.?\d*)\s*,\s*(-?\d+\.?\d*)\s*[])]"
)


def literal_paths(text):
    text = re.sub(r'//[^\n]*|/\*.*?\*/|"(?:[^"\\]|\\.)*"', " ", text, flags=re.DOTALL)
    current = []
    end = 0
    for pair in PAIR.finditer(text):
        if current and text[end : pair.start()].strip() != ",":
            yield current
            current = []
        current.append([float(n) for n in pair.groups()])
        end = pair.end()
    if current:
        yield current


def recipe_matches(folder, rows):
    """Give reviewers a local source file when exactly one has the full sequence."""
    by_start = defaultdict(list)
    for row in rows:
        if row["representation"] in {"nearby", "review", "recipe"}:
            points = row["xz"]
            for path in (points, points[::-1]) if len(points) > 1 else (points,):
                by_start[tuple(path[0])].append((row["id"], path))
    matches = defaultdict(set)
    for source in (folder / "geometry").rglob("*.rs"):
        for path in literal_paths(source.read_text()):
            for index, point in enumerate(path):
                for key, coords in by_start.get(tuple(point), ()):
                    if path[index : index + len(coords)] == coords:
                        matches[key].add(source.relative_to(folder).as_posix())
    return {k: next(iter(v)) for k, v in matches.items() if len(v) == 1}


def check_placements(folder, rows):
    linked = [r for r in rows if "node" in r]
    if not linked:
        return
    index = json.loads((folder / "parcel-index.json").read_bytes())
    nodes = {n["id"]: n for n in index["nodes"]}
    ox, oz = index["parcel"]["origin_game_xz"]
    for row in linked:
        node = nodes.pop(row["node"], None)
        if node is None:
            raise ValueError(f"Missing or repeated node for {row['id']} in {folder}")
        if "xz" not in row:
            continue
        x, _, z = node["xyz_m"]
        center = [sum(values) / len(values) for values in zip(*row["xz"])]
        limit = 0.001 if row["representation"] == "generate" else 1.25
        if math.dist(center, [x + ox, z + oz]) > limit:
            raise ValueError(f"Review moved placement {row['id']} in {folder}")


def assignments(root=obs.ROOT, *, revision=obs.REVISION):
    return {
        r["id"]: (
            str(p.relative_to(root)),
            r["representation"],
            r.get("node", r.get("recipe")),
        )
        for p in obs.packages(root)
        for r in obs.read(p, revision=revision)
    }


def refresh_decisions(overrides, root=obs.ROOT):
    # On a revision bump the previous inventory and its owners still agree.
    # Only staging can read that earlier revision. Builds remain pinned.
    previous = json.loads((root / obs.INDEX).read_bytes())["revision"]
    decisions = assignments(root, revision=previous)
    for key, value in overrides.items():
        if value is None:
            del decisions[key]
        else:
            decisions[key] = value
    return decisions


def stage(source, decisions, out):
    if out.exists() and any(out.iterdir()):
        raise ValueError("Stage into an empty directory")
    if source.keys() != decisions.keys():
        raise ValueError(
            f"Review changed IDs: {sorted(source.keys() ^ decisions.keys())}"
        )
    groups = defaultdict(list)
    for key, (path, status, node) in sorted(decisions.items()):
        p = Path(path)
        if p.is_absolute() or ".." in p.parts or len(p.parts) != 5:
            raise ValueError(f"Invalid package path {p}")
        row = dict(source[key], representation=status)
        if node:
            row["recipe" if status == "recipe" else "node"] = node
        groups[p].append(obs.public_record(row))
    for folder, records in groups.items():
        head = {
            "schema": "mft-observations/1",
            "revision": obs.REVISION,
            "owner": obs.owner_id(folder),
        }
        body = ",\n".join("  " + obs.compact(row) for row in records)
        dest = out / folder / obs.SOURCE
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(obs.compact(head)[:-1] + ',"records":[\n' + body + "\n]}\n")
    index = obs.inventory(out)
    path = out / obs.INDEX
    path.parent.mkdir(exist_ok=True)
    path.write_text(json.dumps(index, indent=2, sort_keys=True) + "\n")
    return index


def verify(repo=None, private_gis=False):
    actual = obs.inventory()
    if actual != json.loads((obs.ROOT / obs.INDEX).read_bytes()):
        raise ValueError("Observation inventory changed")
    source = source_rows(repo) if repo else None
    if source is not None and source.keys() != assignments().keys():
        raise ValueError("Source observation IDs changed")
    for folder in obs.packages():
        rows = obs.read(folder)
        if source is not None:
            for row in rows:
                original = source[row["id"]]
                decisions = {
                    k: row[k] for k in ("representation", "node", "recipe") if k in row
                }
                if row != obs.public_record(original) | decisions:
                    raise ValueError(f"Source mismatch for {row['id']}")
                row.clear()
                row.update(original | decisions)
        check_placements(folder, rows)
        available = [r for r in rows if "xz" in r]
        linked = {r["id"]: r["recipe"] for r in available if "recipe" in r}
        if linked:
            matches = recipe_matches(folder, available)
            for key, path in linked.items():
                if matches.get(key) != path:
                    raise ValueError(f"Review changed recipe for {key} in {folder}")
        if private_gis:
            if source is None:
                raise ValueError("Private GIS requires a local source")
            owner = obs.owner_id(folder)
            dest = obs.ROOT / "target/private-observations" / owner
            dest.mkdir(parents=True, exist_ok=True)
            doc = {"owner": owner, "revision": obs.REVISION, "records": rows}
            (dest / obs.SOURCE).write_text(obs.compact(doc) + "\n")
            features = [obs.feature(owner, row) for row in rows]
            (dest / obs.LAYER).write_text(
                obs.compact({"type": "FeatureCollection", "features": features}) + "\n"
            )
    return actual


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, help="local game repository")
    parser.add_argument(
        "--stage", type=Path, help="empty destination for a reviewed refresh"
    )
    parser.add_argument(
        "--assignments", type=Path, help="override ownership and representation by ID"
    )
    parser.add_argument(
        "--private-gis",
        action="store_true",
        help="write full local survey under ignored target/private-observations",
    )
    args = parser.parse_args()
    if args.private_gis and (not args.source or args.stage):
        parser.error("--private-gis requires --source without --stage")
    if args.stage:
        if not args.source:
            parser.error("--stage requires --source")
        overrides = (
            json.loads(args.assignments.read_bytes()) if args.assignments else {}
        )
        result = stage(
            source_rows(args.source), refresh_decisions(overrides), args.stage
        )
    else:
        if args.assignments:
            parser.error("--assignments requires --stage")
        result = verify(args.source, args.private_gis)
    print(result["records"], "observations in", len(result["packages"]), "packages")
    print(result["representations"])


if __name__ == "__main__":
    main()
