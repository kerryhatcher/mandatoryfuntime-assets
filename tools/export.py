"""From the repository or unpacked Source ZIP, build both sets of files."""

import json
from pathlib import Path
from tempfile import TemporaryDirectory

import park

root = Path(__file__).resolve().parents[1]
pack = root / "parcels/us/ga/bibb/Q073-0648"
target = root / "target"
target.mkdir(exist_ok=True)
# Only publish complete files. Failed source builds leave the live models intact.
with TemporaryDirectory(dir=target) as tmp:
    game, gis = Path(tmp) / "game", Path(tmp) / "gis"
    game.mkdir()
    gis.mkdir()
    park.build(pack, json.loads((pack / "manifest.json").read_text()), game, gis)
    (game / "manifest.json").write_bytes((pack / "manifest.json").read_bytes())
    for folder in (game, gis):
        dest = target / folder.name
        dest.mkdir(exist_ok=True)
        for file in folder.iterdir():
            file.replace(dest / file.name)
