"""Export county GIS parcel polygons into the corresponding model packages."""

import argparse
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]

QUERY = """
WITH requested AS (
    SELECT id, ids, ST_Transform(ST_MakeEnvelope(
        (bounds->>0)::float8, (bounds->>1)::float8,
        (bounds->>2)::float8, (bounds->>3)::float8, 4326), 2240) AS extent
    FROM jsonb_to_recordset($packages$PAYLOAD$packages$::jsonb)
      AS r(id text, ids jsonb, bounds jsonb)
), exact_matches AS MATERIALIZED (
    SELECT r.id, p.parcel_no, p.objectid, p.geom, 'parcel-id' AS match
    FROM requested r
    CROSS JOIN LATERAL jsonb_array_elements_text(r.ids) AS ident(value)
    JOIN county.parcels p ON p.parcel_no = ident.value
), unresolved AS MATERIALIZED (
    SELECT r.* FROM requested r
    WHERE NOT EXISTS (SELECT 1 FROM exact_matches e WHERE e.id = r.id)
), matches AS (
    SELECT * FROM exact_matches
    UNION ALL
    SELECT r.id, p.parcel_no, p.objectid, p.geom, 'extent-overlap' AS match
    FROM unresolved r
    JOIN county.parcels p ON p.geom && r.extent
    WHERE p.parcel_no IS NOT NULL
      AND ST_Intersects(p.geom, r.extent)
      AND ST_Area(ST_Intersection(ST_MakeValid(p.geom), r.extent)) > 0
), polygons AS (
    SELECT id, parcel_no, objectid, match,
      ST_Transform(ST_ForcePolygonCCW(ST_CollectionExtract(
          ST_MakeValid(geom), 3)), 4326) AS geom
    FROM matches
)
SELECT jsonb_build_object('id', r.id, 'features', COALESCE(
    jsonb_agg(jsonb_build_object('type','Feature','id',p.objectid,
      'properties',jsonb_build_object('parcel_no',p.parcel_no,
        'objectid',p.objectid,'match',p.match),
      'geometry',ST_AsGeoJSON(p.geom, 10)::jsonb)
      ORDER BY p.parcel_no,p.objectid) FILTER (WHERE p.geom IS NOT NULL
      AND NOT ST_IsEmpty(p.geom)), '[]'::jsonb))
FROM requested r LEFT JOIN polygons p ON r.id=p.id
GROUP BY r.id ORDER BY r.id;
"""


def export(container):
    packs = {}
    requests = []
    for manifest in sorted((ROOT / "parcels").rglob("manifest.json")):
        pack = manifest.parent
        meta = json.loads(manifest.read_text())
        index = json.loads((pack / "parcel-index.json").read_text())
        ident = meta["id"]
        ids = meta.get("parcel_ids", [])
        # The park predates the parcel_ids field.
        if not ids and not pack.name.startswith("site-"):
            ids = [pack.name]
        requests.append(
            dict(id=ident, ids=[i.replace("-", "") for i in ids], bounds=index["bounds"])
        )
        packs[ident] = pack

    raw = subprocess.check_output(
        [
            "podman", "exec", "-i", container, "sh", "-c",
            'PGOPTIONS="-c default_transaction_read_only=on" psql -XAt -v ON_ERROR_STOP=1 -U "${POSTGRES_USER:-postgres}" -d gis',
        ],
        input=QUERY.replace("PAYLOAD", json.dumps(requests)).encode(),
    )
    records = [json.loads(line) for line in raw.splitlines()]
    if len(records) != len(packs):
        raise ValueError("GIS result does not include every package")

    counts = {"parcel-id": 0, "extent-overlap": 0, "unmatched": 0}
    for record in records:
        pack = packs[record["id"]]
        features = record["features"]
        match = features[0]["properties"]["match"] if features else "unmatched"
        counts[match] += 1
        if not features:
            print("No county polygon matched", record["id"])
        # Preserve the three existing geometry inputs used by the park exporter.
        if pack.name in ("Q073-0648", "Q073-0248", "Q073-0606"):
            continue
        data = {
            "type": "FeatureCollection",
            "source": "Macon-Bibb County Government IT GIS, county.parcels",
            "match": match,
            "features": features,
        }
        (pack / "parcel.geojson").write_text(
            json.dumps(data, separators=(",", ":")) + "\n"
        )
    print(counts)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--container", default="mandatoryfuntime-gis")
    export(parser.parse_args().container)
