"""Load the Rust Vulkan renderer once, including in clean CI checkouts."""

import atexit
from collections import defaultdict, deque
from functools import cache
from time import perf_counter
import sys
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


PROFILE = os.environ.get("MFT_RENDER_PROFILE") == "1"
_samples = defaultdict(list)


def report():
    """Report nearest-rank percentiles without initializing a Vulkan device."""
    from math import ceil
    for label, values in sorted(_samples.items()):
        ordered = sorted(values)
        median, high = (ordered[ceil(len(values) * p) - 1] for p in (.5, .95))
        print(f"{label} ({len(values)} frames) p50 {median:.2f} ms, p95 {high:.2f} ms",
              file=sys.stderr)


if PROFILE:
    atexit.register(report)


class Renderer:
    def __init__(self, mode=None):
        self.started = deque()
        self.device = native().Renderer(
            mode or os.environ.get("MFT_RENDER_DEVICE", "auto")
        )

    def upload(self, key, vertices):
        self.device.upload(
            key, vertices if isinstance(vertices, bytes) else vertices.tobytes()
        )

    def draw(self, dimensions, keys, *, tile_view=None):
        start = perf_counter() if PROFILE else None
        result = self.device.draw(tuple(map(int, dimensions)), keys, tile_view)
        if PROFILE:
            self.record("tile" if tile_view else "preview", start)
        return result

    def record(self, label, start):
        _samples[label + " submit-to-readback"].append((perf_counter() - start) * 1000)
        if self.device.last_gpu_ms is not None:
            _samples[label + " Vulkan pass"].append(self.device.last_gpu_ms)

    def submit(self, dimensions, keys, *, tile_view):
        start = perf_counter() if PROFILE else None
        self.device.submit(dimensions, keys, tile_view)
        if PROFILE:
            self.started.append(start)

    def receive(self):
        result = self.device.receive()
        if PROFILE:
            self.record("tile", self.started.popleft())
        return result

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
