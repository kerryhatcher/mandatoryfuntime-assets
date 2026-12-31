"""Build Macon regional scenery. With no selection, build the four downtown squares."""

import argparse
from collections import defaultdict
from pathlib import Path
from tempfile import TemporaryDirectory

import inventory as inv
import pack
import verify
from regional import DIST, FEATURE, OUT, catalog, coords, load, select


def bundle(tiles, names, complete):
    DIST.mkdir(exist_ok=True, parents=True)
    with TemporaryDirectory(dir=DIST) as tmp:
        stage = Path(tmp)
        for layer in inv.LAYERS:
            entries = {}
            neighbors = defaultdict(list)
            for name in names:
                if coords(name)[0] != layer:
                    continue
                meta = verify.tile(name, tiles[name])
                for key in meta["intersects"]:
                    neighbors[key].append(name)
                archive = pack.archive(OUT / layer / name, stage / (name + ".zip"))
                entries[name] = {
                    **archive,
                    **{
                        k: meta[k]
                        for k in ("members", "triangles", "bounds", "origin_game_xz")
                    },
                }
                print("Verified and archived", name, flush=True)
            if not entries:
                continue
            index = dict(
                schema="mft-region-bundles/1",
                game_commit=inv.COMMIT,
                credits=inv.CREDITS,
                complete=complete,
                tiles=entries,
                neighbors=neighbors,
            )
            suffix = "" if complete else "-selection"
            pack.save(stage / (layer + suffix + ".json"), index)
        for f in sorted(stage.iterdir(), key=lambda f: f.suffix == ".json"):
            f.replace(DIST / f.name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ids", nargs="*")
    parser.add_argument("--layer", choices=inv.LAYERS)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--all", action="store_true")
    mode.add_argument("--pilot", action="store_true")
    parser.add_argument("--bundle", action="store_true")
    parser.add_argument(
        "--existing",
        action="store_true",
        help="Only package previously generated tiles",
    )
    parser.add_argument(
        "--without",
        action="append",
        choices=["buildings", "landcover", "sites", "streets", "rail"],
        default=[],
        help="Leave a layer out of region-downtown",
    )
    args = parser.parse_args()
    if args.without and args.ids != ["region-downtown"]:
        parser.error("--without applies to region-downtown")
    tiles = catalog()
    OUT.mkdir(exist_ok=True, parents=True)
    if args.existing and not args.bundle:
        parser.error("--existing requires --bundle")
    if args.pilot and args.ids:
        parser.error("Choose a pilot or explicit IDs")
    if args.ids == ["region-downtown"]:
        from review import downtown

        layers = [
            k
            for k in ("buildings", "landcover", "sites", "streets", "rail")
            if k not in args.without
        ]
        if not layers or args.all or args.bundle or args.layer:
            parser.error("Select at least one review layer without export flags")
        downtown(tiles, layers)
        return
    feature = None
    if any(FEATURE.fullmatch(k) for k in args.ids):
        if len(args.ids) != 1 or args.all:
            parser.error("Specify a single feature ID")
        feature = args.ids[0]
        layer = "buildings" if feature.startswith("building-") else "landcover"
        matches = [
            p.stem
            for p in (inv.ROOT / layer / inv.SCOPE / "tiles").glob("*.jsonl")
            if ('"id":"' + feature + '"').encode() in p.read_bytes()
        ]
        if len(matches) != 1 or feature not in load(matches[0], tiles[matches[0]]):
            parser.error("Unknown or excluded feature")
        args.ids = matches
    names = select(tiles, args.layer, args.ids, args.all)
    if not args.existing:
        pack.build(inv.binary(), tiles, names)
    if feature:
        dest = pack.single(names[0], feature)
        if args.bundle:
            DIST.mkdir(exist_ok=True, parents=True)
            print(pack.archive(dest, DIST / (feature + ".zip")))
        print(dest)
    elif args.bundle:
        bundle(tiles, names, args.all)


if __name__ == "__main__":
    main()
