"""Exercise the actual consumer against local release files and a cold offline restart."""

import json
import subprocess
import tempfile
import threading
import zipfile
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

root = Path(__file__).resolve().parents[1]
dist = root / "dist"
catalog = json.loads((dist / "catalog.json").read_text())
parcel = "us/ga/bibb/Q073-0648"
library = "us/ga/bibb/Q073-0248"
annex = "us/ga/bibb/Q073-0257"
post = "us/ga/bibb/Q073-0606"
assert set(catalog["parcels"]) == {parcel, library, post}
requests = []


class Handler(SimpleHTTPRequestHandler):
    def do_GET(self):
        requests.append(self.path)
        super().do_GET()


with tempfile.TemporaryDirectory() as tmp:
    tmp = Path(tmp)
    with zipfile.ZipFile(dist / "source.zip") as z:
        z.extractall(tmp)
    subprocess.run(
        [
            "uv",
            "run",
            "--project",
            "tools",
            "--locked",
            "python",
            tmp / "tools/export.py",
        ],
        check=True,
    )
    preview = [root / "target/release/mft-preview", "--check"]
    for ident, site in catalog["parcels"].items():
        subdir = "" if ident == parcel else ident.split("/")[-1]
        game = tmp / "target/game" / subdir
        index = json.loads((game / "parcel-index.json").read_text())
        for node in index["nodes"]:
            asset = game / node["asset"]
            if node["id"] != asset.stem:
                subprocess.run([*preview, asset, "--node", node["id"]], check=True)
        for group in ["game", "gis"]:
            directory = tmp / "target" / group / subdir
            prefix = site["file_prefix"]
            with zipfile.ZipFile(dist / (prefix + group + ".zip")) as archive:
                assert json.loads(archive.read("manifest.json"))["id"] == ident
                if group == "game":
                    archive.extractall(tmp / "packs" / subdir)
                    assert not any(
                        n.endswith("-shared.glb") for n in archive.namelist()
                    )
                for path in directory.iterdir():
                    if path.is_dir() or path.name == "manifest.json":
                        continue
                    asset = site["assets"][path.stem]
                    assert asset["group"] == group
                    filename = asset["url"].split("/")[-1]
                    assert path.read_bytes() == (dist / filename).read_bytes(), (
                        path.name
                    )
                    if path.name == "scene.json":
                        scene = json.loads(path.read_text())
                        for member in scene["members"]:
                            member["asset"] = member["asset"].removesuffix("-shared")
                        assert scene == json.loads(archive.read(path.name))
                    elif (
                        path.suffix == ".glb"
                        and path.with_stem(path.stem + "-shared").exists()
                    ):
                        continue
                    else:
                        alias = path.name.replace("-shared.glb", ".glb")
                        assert path.read_bytes() == archive.read(alias), path.name
    for site in (library, annex, post, parcel):
        for folder in (tmp / "target/game", dist):
            subprocess.run([*preview, "--dir", folder, "--parcel", site], check=True)
    assert (
        not list(dist.glob("*scene.glb")) and not (dist / "intersection.glb").exists()
    )
    assert not list((tmp / "target/game").rglob("scene.glb"))

    def triangles(*args):
        line = subprocess.check_output([*preview, *args], text=True)
        return int(line.split()[-2])

    combined = 0
    for key, shell in [("Q073-0248", "library"), ("Q073-0606", "usps")]:
        pack = tmp / "target/game" / key
        inside = triangles(pack / f"{shell}-interior.glb")
        combined += inside
        for model in ["scene", shell]:
            path = pack / ("scene.json" if model == "scene" else f"{model}.glb")
            assert triangles(path, "--interiors") == triangles(path) + inside
    intersection = dist / "intersection.json"
    total = sum(
        triangles(dist / (s["file_prefix"] + "scene.json"))
        for s in catalog["parcels"].values()
    )
    assert triangles(intersection) == total
    assert triangles(tmp / "packs/intersection.json", "--interiors") == total + combined
    assert triangles(intersection, "--interiors") == total + combined
    assert triangles(intersection, "--node", "stream.water") == triangles(
        dist / "stream.glb", "--node", "stream.water"
    )
    listing = tmp / "list.txt"
    listing.write_text(
        "# relative to this list\ntarget/game/bridge-01.glb\n\ntarget/game/terrain.glb\n"
    )
    lines = subprocess.check_output(
        [*preview, "--list", listing], text=True
    ).splitlines()
    assert (
        len(lines) == 2
        and lines[0].startswith("bridge-01 ")
        and lines[1].startswith("terrain ")
    )
    subprocess.run(
        [*preview, "--dir", tmp / "target/game", "--parcel", parcel], check=True
    )
    with ThreadingHTTPServer(
        ("127.0.0.1", 0), partial(Handler, directory=dist)
    ) as server:
        for entry in [
            entry
            for site in catalog["parcels"].values()
            for entry in site["assets"].values()
        ]:
            entry["url"] = (
                f"http://127.0.0.1:{server.server_port}/" + entry["url"].split("/")[-1]
            )
        lock = tmp / "test.json"
        lock.write_text(json.dumps(catalog))
        cmd = [
            root / "target/debug/examples/fetch",
            lock,
            tmp / "cache",
            parcel,
            "bridge-01",
        ]
        threading.Thread(target=server.serve_forever, daemon=True).start()
        try:
            path = subprocess.check_output(cmd, text=True).strip()
            assert Path(path).read_bytes() == (dist / "bridge-01.glb").read_bytes()
            assert requests == ["/bridge-01.glb"]
            for site in (annex, library, post):
                path2 = subprocess.check_output(
                    [*cmd[:3], site, "scene"], text=True
                ).strip()
                prefix = "Q073-0606-" if site == post else "Q073-0248-"
                assert (
                    Path(path2).read_bytes()
                    == (dist / (prefix + "scene.json")).read_bytes()
                )
            assert requests[1:] == ["/Q073-0248-scene.json", "/Q073-0606-scene.json"]
            enabled = [
                "--cache",
                tmp / "cache",
                "--catalog",
                lock,
                "--parcel",
                annex,
                "--interiors",
            ]
            assert triangles(*enabled) > triangles(*enabled[:-1])
            assert set(requests[3:]) == {
                "/Q073-0248-" + m["asset"] + ".glb"
                for m in json.loads((dist / "Q073-0248-scene.json").read_text())[
                    "members"
                ]
            } | {
                "/Q073-0248-library-interior.glb",
                "/"
                + catalog["parcels"][library]["assets"]["terrain-surface-shared"][
                    "dependencies"
                ][0]["asset"]
                + ".png",
            }
            before = len(requests)
            select = [*enabled[:5], parcel, "intersection", "--node", "usps"]
            triangles(*select)
            assert set(requests[before:]) == {
                "/intersection.json",
                "/scene.json",
                "/Q073-0606-usps.glb",
            }
            triangles(*select, "--offline")
            triangles(*enabled, "--offline")
            # A cold park load must fetch each shared image once. The adjacent
            # post office reuses the library's ground image across parcel IDs.
            full = [*enabled[:5], parcel, "intersection"]
            assert triangles(*full) == total
            images = [name for name in requests if name.endswith((".jpg", ".png"))]
            assert len(images) == len(set(images)) > 1
            assert "/tree-01-shared.glb" in requests and "/tree-01.glb" not in requests
            before = len(requests)
            assert triangles(*full, "--offline") == total
            assert len(requests) == before
        finally:
            server.shutdown()
    assert subprocess.check_output([*cmd, "--offline"], text=True).strip() == path
    subprocess.run(
        [
            *preview,
            "--cache",
            tmp / "cache",
            "--catalog",
            lock,
            "--offline",
            "--parcel",
            parcel,
            "bridge-01",
        ],
        check=True,
    )
