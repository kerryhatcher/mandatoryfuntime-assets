"""Fetch the published release during build. Use Cloudflare credentials only at deploy."""

import argparse
import json
import os
import re
import shutil
import subprocess
import tarfile
import time
from concurrent.futures import ThreadPoolExecutor
from urllib.request import urlopen

from release import DIST, OUT, ROOT, digest, publish, stage, valid_name, valid_tag

POINTER = ROOT / "production.json"
REPO = "https://github.com/kerryhatcher/mandatoryfuntime-assets/releases/download"


def fetch(url, dest, checksum):
    for attempt in range(4):
        try:
            with urlopen(url, timeout=240) as response, dest.open("wb") as target:
                shutil.copyfileobj(response, target)
            break
        except OSError:
            if attempt == 3:
                raise
            time.sleep(2**attempt)
    if digest(dest) != checksum:
        raise ValueError(f"Checksum mismatch: {dest.name}")


def prepare(pointer, repo=REPO):
    tag = pointer["tag"]
    if not valid_tag(tag):
        raise ValueError("Invalid production tag")
    base = f"{repo}/{tag}/"
    DIST.mkdir(exist_ok=True)
    sums = DIST / "SHA256SUMS"
    fetch(base + sums.name, sums, pointer["checksums"])
    files = []
    for line in sums.read_text().splitlines():
        checksum, name = line.split("  ")
        if not valid_name(name) or not re.fullmatch("[a-f0-9]{64}", checksum):
            raise ValueError("Invalid checksum entry")
        files.append((name, checksum))
    with ThreadPoolExecutor(5) as pool:
        list(
            pool.map(lambda item: fetch(base + item[0], DIST / item[0], item[1]), files)
        )
    stage(tag)
    site = ROOT / "dist"
    archive = ROOT / "registry.tar.gz"
    fetch(base + archive.name, archive, pointer["registry"])
    if site.exists():
        shutil.rmtree(site)
    with tarfile.open(archive, "r:gz") as bundle:
        if any(not (m.isfile() or m.isdir()) for m in bundle):
            raise ValueError("Only regular files and directories are allowed")
        bundle.extractall(site, filter="data")
    verify_site()


def verify_site():
    if (ROOT / "dist/api/v1/catalog.json").read_bytes() != (
        OUT / "catalog.json"
    ).read_bytes():
        raise ValueError("Site and release catalogs differ")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("phase", choices=["build", "deploy"])
    phase = parser.parse_args().phase
    if not POINTER.exists():
        # Bootstrap only. The next signed-off release replaces this file.
        if phase == "deploy":
            from urllib.request import Request
            account = os.environ["CLOUDFLARE_ACCOUNT_ID"]
            token = os.environ["CLOUDFLARE_API_TOKEN"]
            for path in ("workers/scripts/mandatoryfun-assets/settings",
                         "r2/buckets/mandatoryfun-assets/objects?per_page=1"):
                request = Request(f"https://api.cloudflare.com/client/v4/accounts/{account}/{path}",
                                  headers={"Authorization": "Bearer " + token})
                with urlopen(request, timeout=30) as response:
                    if not json.load(response)["success"]:
                        raise RuntimeError("Cloudflare check failed")
                print("Verified access to", path)
        print("Waiting for the first verified GitHub release")
        return
    pointer = json.loads(POINTER.read_text())
    if phase == "build":
        prepare(pointer)
        subprocess.run(["node", "package-worker.mjs"], cwd=ROOT, check=True)
    else:
        if os.environ.get("WORKERS_CI_BRANCH", "deploy-assets") != "deploy-assets":
            raise ValueError("Production deployments require deploy-assets")
        stage(pointer["tag"])
        verify_site()
        publish()
        subprocess.run(["npm", "run", "deploy"], cwd=ROOT, check=True)


if __name__ == "__main__":
    main()
