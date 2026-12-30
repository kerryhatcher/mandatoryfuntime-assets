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
(parcel,) = catalog["parcels"]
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
    for path in (tmp / "target").glob("*/*"):
        if path.name == "manifest.json":
            assert json.loads(path.read_text())["id"] == parcel
        else:
            assert path.read_bytes() == (dist / path.name).read_bytes(), path.name
    preview = [root / "target/debug/mft-preview", "--check"]
    index = json.loads((dist / "parcel-index.json").read_text())
    for node in index["nodes"]:
        asset = dist / node["asset"]
        if node["id"] != asset.stem:
            subprocess.run([*preview, asset, "--node", node["id"]], check=True)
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
        for entry in catalog["parcels"][parcel]["assets"].values():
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
