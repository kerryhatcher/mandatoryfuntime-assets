"""Read the game recipes' mesh batches and bake shader colours into glTF."""

import json
import subprocess
from collections import defaultdict
from pathlib import Path
from tempfile import TemporaryDirectory

import numpy as np
import trimesh as tm
from terrain import read_grid


def colour(rgb):
    return (np.array([rgb >> 16, rgb >> 8 & 255, rgb & 255]) / 255) ** 2.2


def collect(pack=None, model="park"):
    if pack is None:
        pack = Path(__file__).resolve().parents[1] / "parcels/us/ga/bibb/Q073-0648"
    manifest = Path(__file__).resolve().parent / "geometry/Cargo.toml"
    groups = defaultdict(list)
    with TemporaryDirectory() as tmp:
        grid = Path(tmp) / "ground.bin"
        grid.write_bytes(read_grid(pack / "ground.tif"))
        subprocess.run(
            [
                "cargo",
                "run",
                "--locked",
                "--quiet",
                "--manifest-path",
                manifest,
                "--",
                tmp,
                grid,
                model,
            ],
            check=True,
        )
        data = json.loads((Path(tmp) / "geometry.json").read_text())
        with (Path(tmp) / "geometry.bin").open("rb") as stream:
            for name, material, rgb, n, count in data["batches"]:
                pos = np.fromfile(stream, "<f4", n * 3).reshape(n, 3)
                normals = np.fromfile(stream, "<f4", n * 3).reshape(n, 3)
                tint = np.fromfile(stream, "<f4", n * 4).reshape(n, 4)
                faces = np.fromfile(stream, "<u4", count).reshape(-1, 3)
                wet = material in ("RealWater", "RealFall")
                rgba = np.full((n, 4), 255, dtype=np.uint8)
                rgba[:, :3] = np.clip(
                    255 * colour(rgb) * (1 if wet else tint[:, :3]), 0, 255
                ).round()
                length = np.linalg.norm(normals, axis=1)
                valid = np.isfinite(length) & (length > 1e-8)
                normals[valid] /= length[valid, None]
                normals[~valid] = [0, 1, 0]
                groups[name].append(
                    tm.Trimesh(
                        pos,
                        faces,
                        vertex_normals=normals,
                        vertex_colors=rgba,
                        metadata={"water": wet, "recipe": material, "tint": tint},
                        process=False,
                    )
                )
            assert not stream.read(1)
    return data, groups
