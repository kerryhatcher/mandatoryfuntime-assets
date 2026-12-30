"""Stage only checksummed release files. Publish the version catalog last."""

import argparse
import json
import os
import re
import shutil
import time
import urllib.error
import urllib.request as http
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from pathlib import Path

ROOT = Path(__file__).resolve().parent
DIST = ROOT.parent / "dist"
OUT = ROOT / "release"
DOMAIN = "https://cdn.mandatoryfun.org"


TYPES = {
    ".glb": "model/gltf-binary",
    ".json": "application/json",
    ".geojson": "application/geo+json",
    ".png": "image/png",
    ".jpg": "image/jpeg",
    ".tif": "image/tiff",
    ".zip": "application/zip",
    ".gz": "application/gzip",
    ".md": "text/plain",
}


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def valid_tag(tag):
    return re.fullmatch(
        r"(?:us-ga-bibb-Q073-(?:0648|0248|0606)-)?v\d+\.\d+\.\d+(?:-preview\.\d+)?", tag
    )


def valid_name(name):
    return re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]*", name)


def stage(tag):
    if not valid_tag(tag):
        raise ValueError("Invalid release tag")
    files = {}
    for line in (DIST / "SHA256SUMS").read_text().splitlines():
        checksum, name = line.split("  ")
        if not valid_name(name) or digest(DIST / name) != checksum:
            raise ValueError(f"Invalid release file {name}")
        files[name] = checksum
    catalog = json.loads((DIST / "catalog.json").read_text())
    base = f"{DOMAIN}/{tag}/"
    catalog.update(release=tag, base=base)
    for site in catalog["parcels"].values():
        if not tag.split("-preview")[0].endswith("v" + site["version"]):
            raise ValueError("Tag and parcel version differ")
        for asset in site["assets"].values():
            name = asset["url"].split("/")[-1]
            if (
                files[name] != asset["sha256"]
                or (DIST / name).stat().st_size != asset["bytes"]
            ):
                raise ValueError(name)
            asset["url"] = base + name
        site["attribution"] = base + site["attribution"].split("/")[-1]
    if OUT.exists():
        shutil.rmtree(OUT)
    OUT.mkdir()
    for name in files:
        if name != "catalog.json":
            (OUT / name).hardlink_to(DIST / name)
    (OUT / "catalog.json").write_text(json.dumps(catalog, indent=2) + "\n")
    files["catalog.json"] = digest(OUT / "catalog.json")
    (OUT / "SHA256SUMS").write_text(
        "".join(f"{v}  {k}\n" for k, v in sorted(files.items()))
    )


def publish():
    tag = json.loads((OUT / "catalog.json").read_text())["release"]
    account = os.environ["CLOUDFLARE_ACCOUNT_ID"]
    url = f"https://api.cloudflare.com/client/v4/accounts/{account}/r2/buckets/mandatoryfun-assets/objects/{tag}/"
    headers = {"Authorization": "Bearer " + os.environ["CLOUDFLARE_API_TOKEN"]}

    def send(file):
        for attempt in range(5):
            try:
                # Reject a tag collision, including on a partial upload retry.
                try:
                    with http.urlopen(
                        http.Request(url + file.name, headers=headers), timeout=180
                    ) as res:
                        if sha256(res.read()).hexdigest() != digest(file):
                            raise ValueError(f"Refusing to replace {tag}/{file.name}")
                        return
                except urllib.error.HTTPError as e:
                    if e.code != 404:
                        raise
                with file.open("rb") as body:
                    req = http.Request(
                        url + file.name,
                        data=body,
                        method="PUT",
                        headers={
                            **headers,
                            "Content-Type": TYPES.get(
                                file.suffix, "application/octet-stream"
                            ),
                            "Cache-Control": "public, max-age=31536000, immutable",
                            "Content-Length": str(file.stat().st_size),
                        },
                    )
                    with http.urlopen(req, timeout=1500) as res:
                        if not json.load(res)["success"]:
                            raise ValueError(file.name)
                print("Uploaded", file.name, flush=True)
                return
            except (OSError, urllib.error.URLError) as e:
                if (
                    attempt == 4
                    or isinstance(e, urllib.error.HTTPError)
                    and e.code in (400, 401, 403, 413)
                ):
                    raise
                time.sleep(2**attempt)

    with ThreadPoolExecutor(8) as pool:
        list(
            pool.map(
                send,
                sorted(
                    (
                        p
                        for p in OUT.iterdir()
                        if p.name not in ("catalog.json", "SHA256SUMS")
                    ),
                    key=lambda p: -p.stat().st_size,
                ),
            )
        )
    send(OUT / "SHA256SUMS")
    send(OUT / "catalog.json")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("tag")
    parser.add_argument("--upload", action="store_true")
    args = parser.parse_args()
    stage(args.tag)
    if args.upload:
        publish()
