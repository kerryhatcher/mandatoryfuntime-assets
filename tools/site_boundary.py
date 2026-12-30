"""An explicit game footprint takes precedence over cadastral geometry."""

import json
from datetime import date

import shapely as sh


def read_site(pack, meta, bounds):
    name = meta["site_boundary"]
    if name != "site-boundary.geojson":
        raise ValueError(f"Unexpected site boundary filename in {pack}")
    path = pack / name
    feature = json.loads(path.read_text())
    props = feature.get("properties") or {}
    if (
        feature.get("type") != "Feature"
        or feature.get("id") != meta["id"]
        or not props.get("source")
    ):
        raise ValueError(f"Expected a sourced Feature for {meta['id']} in {path}")
    date.fromisoformat(props.get("trace_date", ""))
    # GEOS normally closes open rings automatically. Reject those inputs so
    # the native picker and GIS exports always use the same edges.
    land = sh.from_geojson(json.dumps(feature))
    if (
        land.geom_type not in ("Polygon", "MultiPolygon")
        or land.has_z
        or not land.is_valid
        or land.area <= 0
        or not sh.box(-180, -90, 180, 90).covers(land)
        or not land.intersects(sh.box(*bounds))
    ):
        raise ValueError(f"Invalid or misplaced site boundary in {path}")
    return land, feature
