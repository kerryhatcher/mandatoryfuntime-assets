"""An explicit game footprint takes precedence over cadastral geometry."""

import json

import shapely as sh
from shapely.geometry import shape


def read_site(pack, meta, bounds):
    name = meta["site_boundary"]
    if name != "site-boundary.geojson":
        raise ValueError(f"Unexpected site boundary filename in {pack}")
    path = pack / name
    feature = json.loads(path.read_text())
    if (feature.get("type") != "Feature" or feature.get("id") != meta["id"]
            or not (feature.get("properties") or {}).get("source")):
        raise ValueError(f"Expected a sourced Feature for {meta['id']} in {path}")
    land = shape(feature["geometry"])
    if (land.geom_type not in ("Polygon", "MultiPolygon") or land.has_z
            or not land.is_valid or land.area <= 0
            or not sh.box(-180, -90, 180, 90).covers(land)
            or not land.intersects(sh.box(*bounds))):
        raise ValueError(f"Invalid or misplaced site boundary in {path}")
    return land, feature
