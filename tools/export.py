"""From the repository or unpacked Source ZIP, build both sets of files."""

import json
from pathlib import Path

import park

root = Path(__file__).resolve().parents[1]
pack = root / "parcels/us/ga/bibb/Q073-0648"
game, gis = root / "target/game", root / "target/gis"
for folder in (game, gis):
    folder.mkdir(exist_ok=True, parents=True)
park.build(pack, json.loads((pack / "manifest.json").read_text()), game, gis)
(game / "manifest.json").write_bytes((pack / "manifest.json").read_bytes())
