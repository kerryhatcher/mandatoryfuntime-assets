"""Build a private mft-assets catalog from a separate tree and pre-signed URLs."""

import argparse
import hashlib
import json
from pathlib import Path
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[2]
FILES = {"names.json", "signage.glb", "artwork.glb"}


def catalog(directory, urls, parcels):
    result = {}
    for key, url in urls.items():
        parcel, _, name = key.rpartition("/")
        if (
            name not in FILES
            or not parcel
            or not all(
                x.replace("-", "").replace("_", "").isalnum() for x in parcel.split("/")
            )
            or not isinstance(url, str)
            or urlsplit(url).scheme != "https"
            or not urlsplit(url).hostname
        ):
            raise ValueError("Invalid appearance key or URL")
        path = (directory / key).resolve()
        if not path.is_relative_to(directory.resolve()):
            raise ValueError("File outside appearance root")
        index = json.loads((parcels / parcel / "parcel-index.json").read_bytes())
        if index["parcel"]["id"] != parcel:
            raise ValueError("Parcel mismatch")
        data = path.read_bytes()
        if name == "names.json":
            names = json.loads(data)
            if (
                names["schema"] != 1
                or names["parcel"] != parcel
                or not all(
                    isinstance(names[key], str) and names[key].strip()
                    for key in ("name", "address")
                )
            ):
                raise ValueError("Invalid display names")
        elif not data.startswith(b"glTF") or not any(
            node["asset"] == name and node.get("xyz_m") == [0, 0, 0]
            for node in index["nodes"]
        ):
            raise ValueError("No matching parcel-local layer")
        entry = result.setdefault(
            parcel,
            {
                "version": index["parcel"]["version"],
                "bounds": index["bounds"],
                "assets": {},
            },
        )
        entry["assets"][path.stem] = {
            "url": url,
            "bytes": len(data),
            "sha256": hashlib.sha256(data).hexdigest(),
            "format": path.suffix[1:],
        }
    return {"schema": 1, "parcels": result}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument(
        "urls", type=Path, help="JSON mapping relative file keys to signed HTTPS URLs"
    )
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    if any(path.resolve().is_relative_to(ROOT) for path in vars(args).values()):
        parser.error("Keep the private files, URLs and catalog outside the checkout.")
    result = catalog(
        args.directory, json.loads(args.urls.read_bytes()), ROOT / "parcels"
    )
    with args.output.open("x") as out:
        args.output.chmod(0o600)
        json.dump(result, out, indent=2)


if __name__ == "__main__":
    main()
