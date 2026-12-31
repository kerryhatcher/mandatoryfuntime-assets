"""Cache just the files a street scene needs for rendering."""

import json
import re
from zipfile import ZipFile


def unpack_scene(archive, key, directory):
    directory.mkdir(parents=True, exist_ok=True)
    with ZipFile(archive) as pack:
        scene = pack.read(f"{key}/scene.json")
        assets = {member["asset"] for member in json.loads(scene)["members"]}
        if not assets or any(not re.fullmatch(r"[A-Za-z0-9_-]+", name) for name in assets):
            raise ValueError(f"Invalid mesh in {archive}")
        for name in ["manifest.json", "scene.json", *(f"{a}.glb" for a in sorted(assets))]:
            target = directory / name
            info = pack.getinfo(f"{key}/{name}")
            if not target.exists() or target.stat().st_size != info.file_size:
                temporary = target.with_suffix(".tmp")
                temporary.write_bytes(pack.read(info))
                temporary.replace(target)
    return directory / "scene.json"
