# Public gameplay packages

`assets.gameplay` is an optional catalog entry for `gameplay.json`. Its URL,
byte count and SHA-256 follow the same rules as the other files. It has group
`game`, format `json`, and a dependency on the same parcel's `game-height`
GeoTIFF. The web viewer skips this runtime file. A scene can still load on its
own. When using offline ZIPs, obtain the height raster from the GIS pack.

Use the canonical catalog key with the Rust client. Fetch the terrain only
when needed.

```rust
if let Some(place) = client.gameplay(parcel).await? {
    let terrain = client.fetch(parcel, &place.ground.asset).await?;
    for door in &place.doors {
        if let Some(segment) = door.obstacle(door.open, feet_y) {
            // Expand this segment by the player's radius in the walking code.
        }
    }
}
```

For local bytes use `mft_assets::gameplay::Gameplay::parse`. An absent catalog
entry returns `None`. A malformed or mismatched file is an error. Inspect
`missing` before enabling walking. An omitted collision channel gives no
assurance that a place is clear. Keep existing game behavior for missing data.

## Version 1

This small example shows a flight of stairs. Run `just gameplay-check` for
complete examples in `target/gameplay-examples/<parcel>/gameplay.json`.

```json
{
  "schema": "mft-gameplay/1", "parcel": "example", "units": "m", "axes": "Y-up",
  "origin_game_xz": [10, 20], "area": [10, 20, 14, 22],
  "ground": {"asset":"game-height","first_xz":[10,20],"step":1,"diagonal":"right-down","nodata":-9999},
  "floors": [{"plan":[[10,20],[14,20],[14,22],[10,22]],"at":[10,1,20],"slope":[0.5,0],"thick":0.2}],
  "surfaces": [{"kind":"stairs","first":0,"count":1}],
  "solids": [], "walls": [], "cellars": [], "doors": [], "tops": [],
  "lamps": [], "lights": [], "motions": [], "paths": [], "grades": [],
  "missing": ["solids","walls","cellars","doors","tops","lamps","lights","motions","paths","grades","bridge","ramp","window","emissive_windows","water"]
}
```

Coordinates are absolute game metres, with horizontal points in X,Z order.
Subtract `origin_game_xz` once to get scene-local coordinates. Y stays
unchanged. `area` gives the first and last X,Z samples of the raster.
Columns increase X, rows increase Z. Use the triangle diagonal between the
right and down samples. Respect nodata, cellar cuts and graded walks. A
`grades` item holds the walk quads, edge heights and shoulder width used by
the terrain exporter. Paths are ordered centre lines for route checks.

The collision fields follow the public game's `src/world/pack.rs` at
`decc4d67`. Shapes remain in the GLBs. The public recipes can differ from
that game snapshot, particularly the park's graded east walk.

- `solids` are ground obstacle plans. Apply floor and bridge support before
  excluding water underneath. `walls` block over the vertical span from
  `low` to `high` inside their plans. Include invisible edges.
- `floors` are slabs. At a point inside the polygon, use `Floor::height` for
  the top and subtract `thick` for the bottom. `surfaces` tags ranges of
  floors with a zero-based first index and count. Stair flights use the
  walking slope. Treads are visual detail. `cellars` and `tops` pair each
  plan with its height.
- A door's stable key is the parcel ID and `id`. Start with `open`, then
  maintain state in the game. A shut leaf extends from the foot of the hinge
  along `along` for `width`. Swing toward `into` by `swing_rad` using the
  game's easing rate. The closed segment blocks passage only on its storey.
  The current recipes supply hinges. Static GLBs retain closed entrance
  panels for the viewer. A game rendering moving doors needs a shell without
  those panels.
- `lamps` holds position, lumens and range. Lamp entries in `lights` reference
  that array by index. The game chooses nearby lamps within its budget.
  Emissive windows use the game's daylight factor for windows. Clear library
  panes transmit room lighting and have zero emission. Colors are sRGB.
- `motions` holds data only. Water runs along the ordered `flow` line.
  Stream segments hold a plan and end heights. Basins give paired banks,
  water height and nearby falls. Speed is the shader's flow multiplier.
  Near falls add `fall_boost * max(0, 1 - distance / fall_radius)`.
  Unknown kinds keep the static GLB.
- `missing` lists empty arrays and absent feature types. A public exterior
  omits interactive door labels, room layouts and interior cuts. A public
  house uses its ground-level shell as a solid and keeps its porch slabs.

## Checks

`just gameplay-check` uses the local public recipes and reads the resulting
files with the Rust client. It covers Washington Park (Q073-0648), Washington
Memorial Library (Q073-0248), the post office (Q073-0606) and a house on
Lawton Avenue (P074-0577). These checks sample routes and collision geometry.
Full movement, opening a leaf visually, and choosing active lights belong to
the game. Generating the examples does not publish a release.
