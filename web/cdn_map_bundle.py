"""Stage native XYZ PNGs and map vectors outside the website for R2 publication."""

import argparse
from hashlib import sha256
import json
import os
import shutil
import struct
from tempfile import TemporaryFile
from pathlib import Path
import re
from zipfile import ZipFile, ZipInfo, ZIP_STORED

ROOT = Path(__file__).resolve().parent
DIST = ROOT.parent / "dist"
CDN = ROOT / "release"
TILES = ROOT.parent / "target/map-tiles"
BUNDLE = "map-xyz.zip"


def is_bundle(name):
    return name == BUNDLE or bool(re.fullmatch(r"map-xyz\.zip\.[0-9]{3}", name))


def package(archive, limit=1536 * 1024**2):
    """Keep small archives intact. Split larger ZIPs below GitHub's 2 GiB limit."""
    files = {}
    size = archive.stat().st_size
    if size <= limit:
        files[archive.name] = sha(archive)
    else:
        with archive.open("rb") as source:
            for number, offset in enumerate(range(0, size, limit), 1):
                part = archive.with_name(f"{archive.name}.{number:03d}")
                remaining = min(limit, size - offset)
                with part.open("wb") as output:
                    while remaining:
                        chunk = source.read(min(remaining, 1024**2))
                        if not chunk:
                            raise ValueError("Truncated map archive")
                        output.write(chunk)
                        remaining -= len(chunk)
                files[part.name] = sha(part)
        archive.unlink()
    for old in archive.parent.glob(BUNDLE + ".*"):
        if is_bundle(old.name) and old.name not in files:
            old.unlink()
    return files


def expand_parts(directory, parts, destination, base):
    """Only consume parts already verified against the release checksum list."""
    if parts == [BUNDLE]:
        return expand(directory / BUNDLE, destination, base)
    if not parts or sorted(parts) != [f"{BUNDLE}.{n:03d}" for n in range(1, len(parts) + 1)]:
        raise ValueError("Missing or mixed map archive parts")
    with TemporaryFile(dir=directory) as archive:
        for name in sorted(parts):
            with (directory / name).open("rb") as source:
                shutil.copyfileobj(source, archive, length=1024**2)
        archive.seek(0)
        return expand(archive, destination, base)


def sha(path):
    with path.open("rb") as file:
        from hashlib import file_digest
        return file_digest(file, "sha256").hexdigest()


def valid_map_key(name):
    if re.fullmatch(r"regions/(?:index|(?:buildings|landcover)-x-?\d+-z-?\d+)\.json", name):
        return True
    if re.fullmatch(r"map/(?:boundaries|streets)/(?:[A-Za-z0-9_-]+/){3}(?:(?:roads|intersections)/)?[A-Za-z0-9_-]+\.geojson|satellite/tilejson\.json", name):
        return True
    match = re.fullmatch(r"satellite/([0-9]{1,2})/([0-9]+)/([0-9]+)\.png", name)
    if not match:
        return False
    z, x, y = map(int, match.groups())
    return 0 <= z <= 23 and 0 <= x < 2**z and 0 <= y < 2**z


def tile_files(index):
    for z, by_x in index["coverage"].items():
        for x, ranges in by_x.items():
            for start, end in ranges:
                for y in range(start, end + 1):
                    yield f"{z}/{x}/{y}.png"


def publish_index(index, base, prefix):
    published = dict(index)
    pyramid_id = published.get("pyramid_id") or published["version"]
    published.pop("version", None)
    published["pyramid_id"] = pyramid_id
    published["version"] = re.search(r"v(\d+\.\d+\.\d+(?:-preview\.\d+)?)/$", base).group(1)
    published["tiles"] = [base + prefix + "/{z}/{x}/{y}.png"]
    return json.dumps(published, separators=(",", ":"), sort_keys=True).encode()


def validate_png(data):
    if (data[:8] != b"\x89PNG\r\n\x1a\n" or data[12:16] != b"IHDR"
            or len(data) < 24 or struct.unpack(">II", data[16:24]) != (256, 256)):
        raise ValueError("XYZ tiles must be 256x256 PNG images")


def set_checksums(path, updates, remove):
    rows = {}
    for line in path.read_text().splitlines():
        checksum, name = line.split("  ", 1)
        if not remove(name):
            rows[name] = checksum
    rows.update(updates)
    temporary = path.with_suffix(".tmp")
    temporary.write_text("".join(f"{value}  {name}\n" for name, value in sorted(rows.items())))
    temporary.replace(path)


def stage(vectors):
    index = json.loads((TILES / "tilejson.json").read_text())
    prefix = "satellite"
    catalog = json.loads((CDN / "catalog.json").read_text())
    base = catalog["base"]
    names = {}
    transport = DIST / BUNDLE
    temporary = transport.with_suffix(".tmp")
    with ZipFile(temporary, "w", compression=ZIP_STORED, allowZip64=True) as archive:
        def add(key, source=None, data=None):
            if not valid_map_key(key) or key in names:
                raise ValueError("Invalid or duplicate map key " + key)
            target = CDN / key
            target.parent.mkdir(parents=True, exist_ok=True)
            if source is not None:
                data = source.read_bytes()
            if key.endswith(".png"):
                validate_png(data)
            checksum = sha256(data).hexdigest()
            if not target.exists() or sha(target) != checksum:
                staged = target.with_suffix(".tmp")
                if source is not None:
                    staged.unlink(missing_ok=True)
                    try:
                        os.link(source, staged)
                    except OSError:
                        shutil.copyfile(source, staged)
                else:
                    staged.write_bytes(data)
                staged.replace(target)
            archive.writestr(ZipInfo(key, date_time=(1980, 1, 1, 0, 0, 0)), data)
            names[key] = checksum

        count = 0
        for name in tile_files(index):
            add(prefix + "/" + name, TILES / name)
            count += 1
            if count % 25000 == 0:
                print(f"Staged {count} XYZ tiles", flush=True)
        if count != index["tile_count"]:
            raise ValueError("Incomplete XYZ tile pyramid")
        add(prefix + "/tilejson.json", data=publish_index(index, base, prefix))
        for name, source in sorted(vectors.items()):
            add(name, ROOT / source)
    temporary.replace(transport)

    # The transport ZIP is for the GitHub release. R2 receives each
    # independently addressable XYZ tile and vector, not the archive.
    prior = CDN / "SHA256SUMS"
    for line in prior.read_text().splitlines():
        _, name = line.split("  ", 1)
        if valid_map_key(name) and name not in names:
            (CDN / name).unlink(missing_ok=True)
    set_checksums(prior, names, valid_map_key)
    set_checksums(DIST / "SHA256SUMS", package(transport), is_bundle)
    print(f"Staged {count} PNG tiles and {len(vectors)} vectors at {base}{prefix}/", flush=True)


def expand(transport, destination, base):
    """Reconstruct the exact CDN map files from the checksummed transport zip."""
    files = {}
    with ZipFile(transport) as archive:
        names = archive.namelist()
        if len(names) != len(set(names)) or any(not valid_map_key(name) for name in names):
            raise ValueError("Invalid map archive")
        indexes = [name for name in names if name.endswith("/tilejson.json")]
        if len(indexes) != 1:
            raise ValueError("Expected one XYZ TileJSON descriptor")
        descriptor = json.loads(archive.read(indexes[0]))
        prefix = indexes[0].split("/")[0]
        expected = {prefix + "/" + name for name in tile_files(descriptor)}
        if (
            descriptor.get("scheme") != "xyz"
            or descriptor.get("tileSize") != 256
            or descriptor.get("format") != "png"
            or len(expected) != descriptor.get("tile_count")
            or expected != {name for name in names if name.endswith(".png")}
        ):
            raise ValueError("Incomplete or invalid XYZ PNG archive")
        for name in names:
            data = archive.read(name)
            if name.endswith(".png"):
                validate_png(data)
            if name.endswith("/tilejson.json"):
                index = json.loads(data)
                prefix = name.split("/")[0]
                data = publish_index(index, base, prefix)
            target = destination / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
            files[name] = sha256(data).hexdigest()
    return files


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("vector_manifest", type=Path)
    args = parser.parse_args()
    stage(json.loads(args.vector_manifest.read_text()))
