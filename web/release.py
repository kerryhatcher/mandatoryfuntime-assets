"""Stage only checksummed release files. Publish the version catalog last."""

import argparse
import json
import os
import re
import shutil
import time
import urllib.error
import urllib.request as http
from urllib.parse import urlencode
from concurrent.futures import ThreadPoolExecutor
from hashlib import file_digest, md5, sha256
from http.client import HTTPException
from pathlib import Path
from zipfile import ZipFile
from cdn_map_bundle import expand_parts, is_bundle, valid_map_key

ROOT = Path(__file__).resolve().parent
DIST = ROOT.parent / "dist"
OUT = ROOT / "release"
DOMAIN = "https://cdn.mandatoryfun.org"


TYPES = {
    ".css": "text/css",
    ".js": "text/javascript",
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
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


def valid_tag(tag):
    return re.fullmatch(
        r"(?:us-ga-bibb-Q073-(?:0648|0248|0606)-)?v\d+\.\d+\.\d+(?:-preview\.\d+)?", tag
    )


def valid_name(name):
    return re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]*", name)


def valid_cdn_name(name):
    return valid_name(name) or valid_map_key(name)


def expand_streets(transport, index, destination):
    """Restore each tile at its original CDN path after verifying its index entry."""
    tiles = json.loads(index.read_bytes())["tiles"]
    expected = {tile["file"] for tile in tiles}
    with ZipFile(transport) as archive:
        names = archive.namelist()
        if len(expected) != len(tiles) or len(names) != len(expected) or set(names) != expected:
            raise ValueError("Street archive does not match the tile index")
        for tile in tiles:
            name = tile["file"]
            if not re.fullmatch(r"streets-x-?\d+-z-?\d+\.zip", name):
                raise ValueError(f"Invalid street tile name: {name}")
            data = archive.read(name)
            if len(data) != tile["bytes"] or sha256(data).hexdigest() != tile["sha256"]:
                raise ValueError(f"Invalid street tile contents: {name}")
            with (destination / name).open("xb") as output:
                output.write(data)
    return {tile["file"]: tile["sha256"] for tile in tiles}


def stage(tag, rebuild_map=False):
    if not valid_tag(tag):
        raise ValueError("Invalid release tag")
    files = {}
    for line in (DIST / "SHA256SUMS").read_text().splitlines():
        checksum, name = line.split("  ")
        if rebuild_map and (
            is_bundle(name) or name in ("map.json", "map.js", "map.css")
            or re.fullmatch(r"map-[a-f0-9]{20}\.(json|js|css)", name)
        ):
            continue
        if not valid_name(name) or digest(DIST / name) != checksum:
            raise ValueError(f"Invalid release file {name}")
        files[name] = checksum
    catalog = json.loads((DIST / "catalog.json").read_text())
    base = f"{DOMAIN}/{tag}/"
    catalog.update(release=tag, base=base)
    if OUT.exists():
        shutil.rmtree(OUT)
    OUT.mkdir()
    bundle = "parcel-scenes.zip"
    streets = files.pop("street-tiles.zip", None)
    parts = [name for name in files if is_bundle(name)]
    for name in parts:
        files.pop(name)
    for name in files:
        if name not in ("catalog.json", bundle, "intersection.json"):
            (OUT / name).hardlink_to(DIST / name)
    files.pop("intersection.json", None)
    if streets:
        files.update(expand_streets(DIST / "street-tiles.zip", OUT / "roads-network.json", OUT))
    for site in catalog["parcels"].values():
        site["assets"].pop("intersection", None)
    if files.pop(bundle, None):
        with ZipFile(DIST / bundle) as archive:
            extras = json.loads(archive.read("parcels.json"))
            for key, site in extras.items():
                if key in catalog["parcels"] or key != site["id"]:
                    raise ValueError(key)
                for asset in site["assets"].values():
                    name = asset["url"]
                    if not valid_name(name) or name in files:
                        raise ValueError(name)
                    data = archive.read(name)
                    files[name] = sha256(data).hexdigest()
                    (OUT / name).write_bytes(data)
                catalog["parcels"][key] = site
    if parts:
        files.update(expand_parts(DIST, parts, OUT, base))
    registry_version = tuple(map(int, re.search(r"v(\d+)\.(\d+)\.(\d+)", tag).groups()))
    for site in catalog["parcels"].values():
        if not re.fullmatch(r"\d+\.\d+\.\d+", site["version"]):
            raise ValueError("Invalid parcel package version")
        if tuple(map(int, site["version"].split("."))) > registry_version:
            raise ValueError("Registry version predates a parcel package")
        for asset in site["assets"].values():
            name = asset["url"].split("/")[-1]
            if (
                files[name] != asset["sha256"]
                or (OUT / name).stat().st_size != asset["bytes"]
            ):
                raise ValueError(name)
            asset["url"] = base + name
        site["attribution"] = base + site["attribution"].split("/")[-1]
    (OUT / "catalog.json").write_text(json.dumps(catalog, indent=2) + "\n")
    files["catalog.json"] = digest(OUT / "catalog.json")
    (OUT / "SHA256SUMS").write_text(
        "".join(f"{v}  {k}\n" for k, v in sorted(files.items()))
    )


def publish():
    catalog = json.loads((OUT / "catalog.json").read_text())
    tag = catalog["base"].removeprefix(DOMAIN + "/").rstrip("/")
    if not valid_tag(tag) or tag != catalog["release"] or catalog["base"] != f"{DOMAIN}/{tag}/":
        raise ValueError("Invalid release path")
    account = os.environ["CLOUDFLARE_ACCOUNT_ID"]
    if token_id := os.environ.get("CLOUDFLARE_R2_ACCESS_KEY_ID"):
        import r2_upload

        r2_upload.upload(r2_upload.connect(account, token_id), OUT, tag, TYPES)
        return
    url = f"https://api.cloudflare.com/client/v4/accounts/{account}/r2/buckets/mandatoryfun-assets/objects/{tag}/"
    headers = {"Authorization": "Bearer " + os.environ["CLOUDFLARE_API_TOKEN"]}

    # A finished release version is immutable. Check the catalog before any
    # uploads so an already-published version cannot receive a mixed release.
    try:
        with http.urlopen(http.Request(url + "catalog.json", headers=headers), timeout=120) as response:
            if response.read() != (OUT / "catalog.json").read_bytes():
                raise ValueError(f"Version {tag} is already published; choose a new release version")
    except urllib.error.HTTPError as error:
        if error.code != 404:
            raise

    # List once per page so a retry does not redownload the entire release.
    listing = url.split("/objects/")[0] + "/objects?"
    query = dict(prefix=tag + "/", per_page=1000)
    existing = {}
    while True:
        req = http.Request(listing + urlencode(query), headers=headers)
        with http.urlopen(req, timeout=120) as response:
            result = json.load(response)
        if not result["success"] or not isinstance(result["result"], list):
            raise ValueError("Cannot check release prefix")
        for obj in result["result"]:
            existing[obj["key"].removeprefix(tag + "/")] = obj
        cursor = result.get("result_info", {}).get("cursor")
        if not cursor:
            break
        query["cursor"] = cursor
    print(f"Found {len(existing)} objects at {tag}", flush=True)

    def send(file):
        name = file.relative_to(OUT).as_posix()
        obj = existing.get(name)
        if obj and obj["size"] == file.stat().st_size:
            # R2 single-part ETags are transport checks. Catalog integrity uses SHA-256.
            if md5(file.read_bytes(), usedforsecurity=False).hexdigest() == obj["etag"]:
                return
        for attempt in range(12):
            try:
                if obj or attempt:
                    # Reject a tag collision, including on a partial upload retry.
                    try:
                        with http.urlopen(
                            http.Request(url + name, headers=headers), timeout=180
                        ) as res:
                            if sha256(res.read()).hexdigest() != digest(file):
                                raise ValueError(
                                    f"Refusing to replace {tag}/{name}"
                                )
                            return
                    except urllib.error.HTTPError as e:
                        if e.code != 404:
                            raise
                with file.open("rb") as body:
                    req = http.Request(
                        url + name,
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
                print("Uploaded", name, flush=True)
                return
            except (OSError, HTTPException) as e:
                if (
                    attempt == 11
                    or isinstance(e, urllib.error.HTTPError)
                    and e.code in (400, 401, 403, 413)
                ):
                    raise
                if isinstance(e, urllib.error.HTTPError) and e.code == 429:
                    time.sleep(int(e.headers.get("Retry-After", "60")) + 1)
                else:
                    time.sleep(min(60, 2**attempt))

    with ThreadPoolExecutor(16) as pool:
        list(
            pool.map(
                send,
                sorted(
                    (
                        p
                        for p in OUT.rglob("*")
                        if p.is_file() and p.name not in ("catalog.json", "SHA256SUMS")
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
