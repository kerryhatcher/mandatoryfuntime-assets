"""Load the Rust Vulkan renderer once, including in clean CI checkouts."""

from functools import cache
import importlib.util
import json
import os
from pathlib import Path
import subprocess


@cache
def native():
    manifest = Path(__file__).resolve().parents[1] / "tools/renderer/Cargo.toml"
    result = subprocess.run(
        [
            "cargo",
            "build",
            "--release",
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
        if (
            item.get("reason") != "compiler-artifact"
            or item["target"]["name"] != "mft_renderer"
        ):
            continue
        # Cargo emits platform library names rather than Python extension suffixes.
        from importlib.machinery import ExtensionFileLoader

        path = item["filenames"][0]
        spec = importlib.util.spec_from_loader(
            "mft_renderer", ExtensionFileLoader("mft_renderer", path)
        )
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module
    raise RuntimeError("Cargo did not report the mft_renderer library")


class Renderer:
    def __init__(self, mode=None):
        self.device = native().Renderer(
            mode or os.environ.get("MFT_RENDER_DEVICE", "auto")
        )

    def upload(self, key, vertices):
        self.device.upload(
            key, vertices if isinstance(vertices, bytes) else vertices.tobytes()
        )

    def draw(self, dimensions, keys, *, tile_view=None):
        return self.device.draw(tuple(map(int, dimensions)), keys, tile_view)

    def submit(self, dimensions, keys, *, tile_view):
        self.device.submit(dimensions, keys, tile_view)

    def receive(self):
        return self.device.receive()

    def drop(self, key):
        self.device.release(key)


@cache
def renderer():
    return Renderer()


def frame_image(data, source, size):
    """Resize directly from the native frame and decode its bottom-up rows."""
    from PIL import Image

    if size != source:
        data = native().resize(data, source, size)
    return Image.frombytes("RGBA", size, data, "raw", "RGBA", 0, -1)
