"""Build, serve and deploy a matched registry and CDN from a checkout."""

import argparse
import json
import os
import re
import subprocess
import time
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread
from urllib.request import Request, urlopen

import release

WEB = release.ROOT
PROJECT = WEB.parent
SITE = WEB / "dist"
CDN = release.OUT
API = SITE / "api/v1/catalog.json"
DOMAIN = "https://assets.mandatoryfun.org"


def run(*args, cwd=WEB):
    subprocess.run(args, cwd=cwd, check=True)


def registry(tag):
    release.stage(tag, rebuild_map=True)
    os.environ.setdefault("OPENBLAS_NUM_THREADS", "1")
    run(
        "uv",
        "run",
        "--project",
        "tools",
        "--locked",
        "python",
        "tools/verify_terrain.py",
        cwd=PROJECT,
    )
    run(
        "npm",
        "ci",
        "--prefix",
        "tools/validator",
        "--ignore-scripts",
        "--no-audit",
        cwd=PROJECT,
    )
    run("node", "tools/validator/check.mjs", "--registry", cwd=PROJECT)
    run(
        "uv",
        "run",
        "--project",
        "tools",
        "--locked",
        "python",
        "web/thumbs.py",
        cwd=PROJECT,
    )
    run("npm", "ci", "--no-audit")
    run("npm", "run", "build")
    verify()
    run("npm", "test")
    run("npm", "run", "deploy", "--", "--dry-run")


def verify():
    catalog = json.loads(API.read_bytes())
    if API.read_bytes() != (CDN / "catalog.json").read_bytes():
        raise ValueError("Site and CDN catalogs differ")
    checks = {}
    for line in (CDN / "SHA256SUMS").read_text().splitlines():
        checksum, name = line.split("  ")
        if (
            not release.valid_cdn_name(name)
            or name in checks
            or release.digest(CDN / name) != checksum
        ):
            raise ValueError("Bad CDN checksum for " + name)
        checks[name] = checksum
    if set(checks) != {p.relative_to(CDN).as_posix() for p in CDN.rglob("*") if p.is_file() and p.name != "SHA256SUMS"}:
        raise ValueError("CDN files do not match checksum list")
    if (
        (SITE / "layers").exists()
        or (SITE / "regions").exists()
        or any(SITE.rglob("*.geojson"))
        or any(SITE.rglob("*.tif"))
    ):
        raise ValueError("GIS layers belong on the CDN")
    regions = json.loads((CDN / "regions/index.json").read_bytes())
    for layer in ("buildings", "landcover"):
        if not regions[layer] or any(
            f"regions/{tile['id']}.json" not in checks for tile in regions[layer]
        ):
            raise ValueError(f"Incomplete regional map layer: {layer}")
    page = (SITE / "map/index.html").read_text()
    files = re.findall(
        re.escape(catalog["base"]) + r"(map\.(?:css|json|js))", page
    )
    if {Path(f).suffix for f in files} != {".js", ".css", ".json"} or not set(
        files
    ) <= checks.keys():
        raise ValueError("Missing CDN map assets")
    for parcel in catalog["parcels"].values():
        for a in parcel["assets"].values():
            if checks.get(a["url"].removeprefix(catalog["base"])) != a["sha256"]:
                raise ValueError(a["url"])
    if (SITE / "satellite-tiles").exists() or (SITE / "satellite").exists():
        raise ValueError("Satellite imagery belongs on the CDN")
    tilejsons = list(CDN.glob("satellite/tilejson.json"))
    if not tilejsons:
        raise ValueError("Missing standard XYZ tile index")
    for tilejson in tilejsons:
        index = json.loads(tilejson.read_text())
        if index["tiles"] != [catalog["base"] + tilejson.parent.name + "/{z}/{x}/{y}.png"]:
            raise ValueError("TileJSON URL does not match CDN")
        if index["tile_count"] != sum(1 for p in tilejson.parent.rglob("*.png")):
            raise ValueError("Incomplete satellite pyramid")
    print(
        f"Verified {len(checks)} files for {len(catalog['parcels'])} parcels",
        flush=True,
    )
    return catalog


def normalize_map(html):
    # Cloudflare Web Analytics can inject a beacon just before </body>.
    return re.sub(
        rb'<script [^>]*src="https://static\.cloudflareinsights\.com/beacon\.min\.js'
        rb'(?:/\w+)?" [^>]*data-cf-beacon=[^>]*></script>\n?(?=</body>)',
        b"",
        html,
        count=1,
    )


def check_remote(url, expected):
    for i in range(6):
        try:
            request = Request(
                url, headers={"User-Agent": "MandatoryFunAssets/1.0", "Origin": DOMAIN}
            )
            with urlopen(request, timeout=45) as response:
                actual = response.read()
                if url == DOMAIN + "/map/":
                    actual = normalize_map(actual)
                if actual == expected:
                    return
        except OSError:
            if i == 5:
                raise
        time.sleep(2**i)
    raise ValueError("Published file differs from the build: " + url)


def credentials():
    # Prefer explicitly supplied deployment credentials. Local OAuth stays local.
    if not os.environ.get("CLOUDFLARE_ACCOUNT_ID"):
        os.environ["CLOUDFLARE_ACCOUNT_ID"] = subprocess.check_output(
            ["gh", "variable", "get", "CLOUDFLARE_ACCOUNT_ID"], text=True, cwd=PROJECT
        ).strip()
    if not os.environ.get("CLOUDFLARE_API_TOKEN"):
        if os.environ.get("CI"):
            raise RuntimeError("Set CLOUDFLARE_API_TOKEN for direct deployment")
        auth = json.loads(
            subprocess.check_output(["wrangler", "auth", "token", "--json"])
        )
        os.environ["CLOUDFLARE_API_TOKEN"] = auth["token"]


def deploy(mode):
    catalog = verify()
    credentials()
    if mode != "deploy-site":
        release.publish()
    map_files = [CDN / name for name in ("map.js", "map.css", "map.json")]
    for p in [CDN / "catalog.json", CDN / "SHA256SUMS", *map_files, *CDN.glob("satellite/tilejson.json")]:
        check_remote(catalog["base"] + p.relative_to(CDN).as_posix(), p.read_bytes())
    if mode != "deploy-cdn":
        run("node", "package-worker.mjs")
        run("npm", "run", "deploy")
        check_remote(DOMAIN + "/api/v1/catalog.json", API.read_bytes())
        check_remote(DOMAIN + "/map/", (SITE / "map/index.html").read_bytes())


def serve(site_port, cdn_port):
    catalog = verify()
    base = catalog["base"].encode()
    local = f"http://127.0.0.1:{cdn_port}/".encode()

    class Handler(SimpleHTTPRequestHandler):
        def end_headers(self):
            self.send_header(
                "Access-Control-Allow-Origin", f"http://127.0.0.1:{site_port}"
            )
            if self.path.split("?")[0].endswith(".tif"):
                self.send_header("Accept-Ranges", "bytes")
                self.send_header(
                    "Access-Control-Expose-Headers", "Accept-Ranges, Content-Range"
                )
            self.send_header("Cache-Control", "no-store")
            super().end_headers()

        def send_head(self):
            # Translate only the local preview responses. Production artifacts stay intact.
            from hashlib import sha256
            from io import BytesIO

            path = Path(self.translate_path(self.path))
            if path.is_dir() and self.path.split("?")[0].endswith("/"):
                path = path / "index.html"
            # GDAL /vsicurl reads a COG in single byte ranges. Match R2 locally.
            if path.suffix == ".tif" and path.is_file():
                size = path.stat().st_size
                request = re.fullmatch(
                    r"bytes=([0-9]*)-([0-9]*)", self.headers.get("Range", "")
                )
                if request and any(request.groups()):
                    left, right = request.groups()
                    start = int(left) if left else max(0, size - int(right))
                    end = min(int(right), size - 1) if left and right else size - 1
                    if start > end:
                        self.send_response(416)
                        self.send_header("Content-Range", f"bytes */{size}")
                        self.send_header("Content-Length", "0")
                        self.end_headers()
                        return None
                    self.send_response(206)
                    self.send_header("Content-Type", "image/tiff")
                    self.send_header("Content-Length", str(end - start + 1))
                    self.send_header("Content-Range", f"bytes {start}-{end}/{size}")
                    self.end_headers()
                    with path.open("rb") as stream:
                        stream.seek(start)
                        return BytesIO(stream.read(end - start + 1))
            if path.is_file() and (
                path.suffix == ".html"
                or path.name == "catalog.json"
                or path.name == "SHA256SUMS"
                or path.name == "map.json"
                or path.name == "tilejson.json"
            ):
                body = path.read_bytes().replace(base, local)
                if path.name == "SHA256SUMS":
                    for p in [CDN / "catalog.json", CDN / "map.json", *CDN.glob("satellite/tilejson.json")]:
                        body = body.replace(
                            release.digest(p).encode(),
                            sha256(p.read_bytes().replace(base, local))
                            .hexdigest()
                            .encode(),
                        )
                self.send_response(200)
                self.send_header("Content-Type", self.guess_type(str(path)))
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                return BytesIO(body)
            return super().send_head()

    with (
        ThreadingHTTPServer(
            ("127.0.0.1", cdn_port), partial(Handler, directory=str(CDN))
        ) as cdn,
        ThreadingHTTPServer(
            ("127.0.0.1", site_port), partial(Handler, directory=str(SITE))
        ) as site,
    ):
        Thread(target=cdn.serve_forever, daemon=True).start()
        print(f"Site http://127.0.0.1:{site_port}/   CDN {local.decode()}", flush=True)
        try:
            site.serve_forever()
        except KeyboardInterrupt:
            pass


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "command",
        choices=["registry", "verify", "serve", "deploy", "deploy-cdn", "deploy-site"],
    )
    parser.add_argument("--tag")
    parser.add_argument("--site-port", type=int, default=4391)
    parser.add_argument("--cdn-port", type=int, default=4392)
    args = parser.parse_args()
    if args.command == "registry":
        registry(args.tag)
    elif args.command == "verify":
        verify()
    elif args.command == "serve":
        serve(args.site_port, args.cdn_port)
    else:
        deploy(args.command)
