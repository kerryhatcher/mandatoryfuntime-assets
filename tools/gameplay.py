"""Package public recipe data in game coordinates, alongside (never in) scene.json."""

import json


def write(folder, meta, recipe, x, z, shape, *, exterior=False):
    rows, cols = shape
    # Copy only known channels. The exterior exporter must never supply indoor
    # labels, cellars or interactive leaves, even if a recipe defines them.
    data = {key: recipe[key] for key in (
        "solids", "walls", "floors", "surfaces", "lamps", "lights", "motions", "paths"
    )}
    for key in ("doors", "cellars", "tops", "grades"):
        data[key] = [] if exterior else recipe[key]
    missing = [key for key in ("solids", "walls", "floors", "doors", "lamps",
                               "lights", "motions", "paths", "cellars", "tops")
               if not data[key]]
    if exterior:
        missing.append("interior")
    for motion in data["motions"]:
        if motion.get("fallback") != "static":
            raise ValueError("Motion must support static display")
    if len({door["id"] for door in data["doors"]}) != len(data["doors"]):
        raise ValueError(f"Duplicate door in {meta['id']}")
    data.update(
        schema="mft-gameplay/1", parcel=meta["id"], units="m", axes="Y-up",
        origin_game_xz=meta["origin_game_xz"],
        area=[x, z, x + cols - 1, z + rows - 1],
        ground=dict(asset="game-height", first_xz=[x, z], step=1,
                    diagonal="right-down", nodata=-9999),
        missing=missing,
    )
    (folder / "gameplay.json").write_text(
        json.dumps(data, allow_nan=False, separators=(",", ":")) + "\n"
    )


def catalog(assets, parcel):
    """Keep the sidecar out of the viewer's model list and the lazy scene graph."""
    assets["gameplay"].update(
        runtime_only=True, dependencies=[dict(parcel=parcel, asset="game-height")]
    )
