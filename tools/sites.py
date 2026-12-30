"""Refresh the two intersection sites from the pinned game and local county GIS."""

import hashlib
import json
import struct
import subprocess
import sys
from pathlib import Path
from terrain import write_grid

from snapshot import PACK, REV

SITES = {
    "Q073-0248": (
        "Washington Memorial Library",
        ["Q073-0248", "Q073-0257"],
        (-850, 490),
        "library",
    ),
    "Q073-0606": ("College Street Post Office", ["Q073-0606"], (-970, 395), "usps"),
}


def snapshot(game):
    for key, (name, ids, (cx, cz), model) in SITES.items():
        pack = PACK.parent / key
        pack.mkdir(exist_ok=True)
        meta = json.loads((PACK / "manifest.json").read_text())
        for field in [
            "bridge_game_xz",
            "bridge_wall_height_m",
            "bridge_wall_offset_m",
            "game_grid",
            "game_grid_sha256",
        ]:
            del meta[field]
        meta.update(
            id=f"us/ga/bibb/{key}",
            name=name + ", Macon, Georgia",
            parcel_ids=ids,
            model=model,
            credits="Kerry Hatcher (MIT), Macon-Bibb County Government IT GIS (parcel and underlying game terrain)",
            origin_game_xz=[cx, cz],
            boundary="Macon-Bibb County parcels " + ", ".join(ids),
            game_grids={},
        )
        left, top, width, height = cx - 135, cz - 125, 270, 250
        crop = bytearray(struct.pack("<5i", 1, left, top, width, height))
        tiles = []
        for x in [-2000, -1000]:
            if left >= x + 1000 or left + width <= x:
                continue
            path = f"data/ground/1m/x{x}_z0.bin"
            raw = subprocess.check_output(["git", "-C", game, "show", f"{REV}:{path}"])
            assert struct.unpack_from("<5i", raw) == (1, x, 0, 1000, 1000)
            meta["game_grids"][path] = hashlib.sha256(raw).hexdigest()
            tiles.append((x, raw))
        for row in range(top, top + height):
            for x, raw in tiles:
                begin = max(left, x) - x
                end = min(left + width, x + 1000) - x
                offset = 20 + 2000 * row
                crop.extend(raw[offset + 2 * begin : offset + 2 * end])
        assert len(crop) == 20 + width * height * 2
        meta["crop_sha256"] = hashlib.sha256(crop).hexdigest()
        write_grid(pack / "ground.tif", crop)
        features = []
        for ident in ids:
            sql = f"""SELECT ST_AsGeoJSON(ST_ForcePolygonCCW(ST_Transform(geom,4326)),10)
            FROM county.parcels WHERE parcel_no='{ident.replace("-","")}' AND ST_IsValid(geom);"""
            raw = subprocess.check_output(
                [
                    "podman",
                    "exec",
                    "-i",
                    "mandatoryfuntime-gis",
                    "sh",
                    "-c",
                    'PGOPTIONS="-c default_transaction_read_only=on" psql -XAt -v ON_ERROR_STOP=1 -U "${POSTGRES_USER:-postgres}" -d gis',
                ],
                input=sql.encode(),
            )
            features.append(
                dict(
                    type="Feature",
                    id=ident,
                    properties={"parcel_no": ident},
                    geometry=json.loads(raw),
                )
            )
        (pack / "parcel.geojson").write_text(
            json.dumps(dict(type="FeatureCollection", features=features), indent=2)
            + "\n"
        )
        (pack / "manifest.json").write_text(json.dumps(meta, indent=2) + "\n")


if __name__ == "__main__":
    snapshot(Path(sys.argv[1]))
