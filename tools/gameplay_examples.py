"""Build the public gameplay examples without rendering GLBs or publishing."""

import json
import os
import struct
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

import gameplay
from exteriors import export, topography
from terrain import read_grid

TOOLS = Path(__file__).resolve().parent


def build(root):
    root.mkdir(parents=True, exist_ok=True)
    for parcel in ("Q073-0648", "Q073-0248", "Q073-0606", "P074-0577"):
        pack = export.PACKS / parcel
        meta = json.loads((pack / "manifest.json").read_text())
        dest = root / parcel
        dest.mkdir(exist_ok=True)
        exterior = "module" in meta
        manifest = TOOLS / ("exteriors/rust" if exterior else "geometry") / "Cargo.toml"
        cargo = ["cargo", "run", "--quiet", "--locked", "--manifest-path", manifest, "--"]
        with TemporaryDirectory() as tmp:
            raw = Path(tmp)
            if exterior:
                subprocess.run([*cargo, meta["module"]], check=True,
                               env=dict(os.environ, MFT_OUTPUT=tmp))
                index, meshes, recipe = export.generate(pack, raw)
                with subprocess.Popen([*cargo, "--terrain"], stdin=subprocess.PIPE,
                                      stdout=subprocess.PIPE) as sampler:
                    land, _, _ = topography.footprint(index, meshes, pack)
                    x, z, grid, _ = topography.sample(sampler, land)
                    shape = grid.shape
                    sampler.stdin.close()
                    if sampler.wait():
                        raise RuntimeError("Terrain sampling failed")
            else:
                grid = read_grid(pack / "ground.tif")
                _, x, z, cols, rows = struct.unpack_from("<5i", grid)
                shape = (rows, cols)
                (raw / "grid").write_bytes(grid)
                subprocess.run([*cargo, raw, raw / "grid", meta.get("model", "park")],
                               check=True)
                recipe = json.loads((raw / "geometry.json").read_bytes())["gameplay"]
            gameplay.write(dest, meta, recipe, x, z, shape, exterior=exterior)
            data = json.loads((dest / "gameplay.json").read_bytes())
            for channel, entries in recipe.items():
                if data[channel] != entries:
                    raise ValueError(f"Round trip mismatch in {parcel}/{channel}")
                if not entries and channel not in data["missing"]:
                    raise ValueError(f"Unreported omission in {parcel}/{channel}")
            print(parcel, {k: len(v) for k, v in recipe.items() if v}, flush=True)


if __name__ == "__main__":
    build(export.ROOT / "target/gameplay-examples")
