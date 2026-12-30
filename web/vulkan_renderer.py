"""Send packed XYZ/RGB triangles to the persistent Rust rasterizer."""

import atexit
from functools import cache
import json
import os
from pathlib import Path
import subprocess


@cache
def executable():
    manifest = Path(__file__).resolve().parents[1] / "tools/renderer/Cargo.toml"
    result = subprocess.run(
        [
            "cargo",
            "build",
            "--locked",
            "--manifest-path",
            str(manifest),
            "--message-format=json-render-diagnostics",
        ],
        check=True,
        stdout=subprocess.PIPE,
        text=True,
    )
    for line in result.stdout.splitlines():
        item = json.loads(line)
        if item.get("executable") and item["target"]["name"] == "mft-renderer":
            return item["executable"]
    raise RuntimeError("Cargo did not report the mft-renderer executable")


class Renderer:
    def __init__(self, mode):
        self.process = subprocess.Popen(
            [executable(), mode],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
        )
        if self.process.stdout.readline() != b"ready\n":
            self.close()
            raise RuntimeError(f"Could not initialize Vulkan renderer ({mode})")

    def close(self):
        try:
            self.process.stdin.close()
        finally:
            self.process.stdout.close()
            self.process.wait()

    def send(self, op, **fields):
        self.process.stdin.write(
            (json.dumps(dict(op=op, **fields), allow_nan=False) + "\n").encode()
        )

    def upload(self, key, vertices):
        data = memoryview(vertices).cast("B")
        self.send("upload", id=key, bytes=len(data))
        self.process.stdin.write(data)

    def drop(self, key):
        self.send("drop", id=key)

    def draw(self, dimensions, keys, *, tile_view=None):
        w, h = map(int, dimensions)
        self.send(
            "tile" if tile_view else "thumbnail",
            size=[w, h],
            ids=keys,
            view=tile_view or [0, 0, 1, 1],
        )
        self.process.stdin.flush()
        pixels = self.process.stdout.read(w * h * 4)
        if len(pixels) != w * h * 4:
            raise RuntimeError(f"Renderer exited during {w} × {h} readback")
        return pixels


@cache
def renderer():
    worker = Renderer(os.environ.get("MFT_RENDER_DEVICE", "auto"))
    atexit.register(worker.close)
    return worker
