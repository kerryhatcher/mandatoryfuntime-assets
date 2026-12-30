"""Optional local refresh of county boundaries used for exterior terrain clips."""

import json
import re
import subprocess
from pathlib import Path

root = Path(__file__).resolve().parents[1]
ids = set()
for path in (root / "parcels/us/ga/bibb").glob("*/manifest.json"):
    parcel = json.loads(path.read_text())
    if "module" in parcel:
        ids.update(parcel["parcel_ids"])
keys = {key.replace("-", ""): key for key in ids}
assert all(re.fullmatch("[A-Za-z0-9]+", key) for key in keys)
sql = f"""
SELECT json_build_object('type','Feature','id',parcel_no,'properties',
  json_build_object('source','Macon-Bibb County Government IT GIS'),
  'geometry',ST_AsGeoJSON(ST_ForcePolygonCCW(ST_Transform(geom,4326)),10)::json)
FROM county.parcels
WHERE parcel_no IN ({",".join(repr(k) for k in sorted(keys))})
  AND ST_IsValid(geom) AND NOT ST_IsEmpty(geom)
ORDER BY parcel_no;
"""
records = subprocess.check_output(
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
features = []
for line in records.splitlines():
    feature = json.loads(line)
    feature["id"] = keys.pop(feature["id"])
    features.append(feature)
print(len(features), "valid county polygons. Unmatched IDs:", list(keys.values())[:12])
out = root / "tools/exteriors/boundaries.geojson"
out.write_text(
    '{"type":"FeatureCollection","features":[\n'
    + ",\n".join(json.dumps(f, separators=(",", ":")) for f in features)
    + "\n]}\n"
)
