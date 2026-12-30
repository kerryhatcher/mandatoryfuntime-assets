"""Local only. Extract one parcel boundary and a cropped game grid at the reviewed commit."""

import hashlib
import json
import struct
import subprocess
import sys
from pathlib import Path
from terrain import write_grid

ROOT = Path(__file__).resolve().parents[1]
PACK = ROOT / "parcels/us/ga/bibb/Q073-0648"
REV = "4efa1650847b3f1777ecf293fd1416aa99fdca5e"
GRID = "data/ground/1m/x-1000_z0.bin"


def snapshot(game):
    raw = subprocess.check_output(["git", "-C", game, "show", f"{REV}:{GRID}"])
    step, x, z, w, h = struct.unpack_from("<5i", raw)
    assert (step, x, z, w, h) == (1, -1000, 0, 1000, 1000)
    # Include a margin around the parcel for clipping triangle edges.
    left, top, width, height = -930, 300, 180, 200
    crop = bytearray(struct.pack("<5i", step, left, top, width, height))
    for row in range(top, top + height):
        start = 20 + 2 * ((row - z) * w + left - x)
        crop.extend(raw[start : start + 2 * width])
    sql = """SELECT ST_AsGeoJSON(ST_ForcePolygonCCW(ST_Transform(geom,4326)),10)
             FROM county.parcels WHERE parcel_no='Q0730648' AND ST_IsValid(geom);"""
    result = subprocess.check_output(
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
    geometry = json.loads(result)
    assert geometry["type"] == "MultiPolygon"
    write_grid(PACK / "ground.tif", crop)
    (PACK / "parcel.geojson").write_text(json.dumps(geometry, indent=2) + "\n")
    print(REV, GRID, hashlib.sha256(raw).hexdigest(), hashlib.sha256(crop).hexdigest())


if __name__ == "__main__":
    snapshot(sys.argv[1])
