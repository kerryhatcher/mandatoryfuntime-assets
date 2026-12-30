# Authored site boundaries

A site defines the ground covered by a game asset. It can have no tax parcel, use part of a parcel or extend beyond one. Keep the existing asset ID and county records whenever possible. Each site uses the usual recipe, index, wiki, preview and downloads.

| Site | How the boundary was drawn |
| --- | --- |
| [Triangle Plaza](../parcels/us/ga/bibb/site-triangle-plaza/) | The plaza at 32°50′15.1″ N, 83°37′42.5″ W uses the game's cobbles, brick band and planting edges. The shopfronts and the flowerbed across the street are separate. Check the provisional perimeter when Second Street is exported. |
| [Washington Park](../parcels/us/ga/bibb/Q073-0648/) | The county polygon plus the existing game lawn, pavement art, east paths and long stairs. The original parcel polygon remains a separate GIS download. The boundary makes no claim about former road use. |
| [Mulberry Street parking deck](../parcels/us/ga/bibb/R073-0283/) | The existing six-story garage uses its mapped building footprint. Search for 440 Mulberry or the county address, 448 Mulberry. |
| [AT&T building](../parcels/us/ga/bibb/site-att-georgia-ave/) | The 2022 county building footprint defines a simple shell within utility parcel UTIL102A. |
| [Poplar Park](../parcels/us/ga/bibb/site-poplar-park-first-st/) | The First to Second Street median follows the two mapped lawns, pavilion paving and sign pad. The street packs retain the raised pavement layers. |

## Add a boundary

1. Find the existing pack by address, aliases and location. For a new exterior use a stable `site-<slug>` under `parcels/us/ga/bibb/` and [register its recipe](../tools/exteriors/README.md). Use an empty `parcel_ids` list when there are no known numbers.
2. Set `"site_boundary": "site-boundary.geojson"` and update the human-readable boundary description in the manifest. Place a single WGS84 GeoJSON Feature beside it. Its ID must match the full manifest ID. Include a source and ISO trace date in its properties. Use closed longitude/latitude rings in a valid Polygon or MultiPolygon. Interior rings exclude ground. Keep county exports in `parcel.geojson`.
3. Trace adjoining pavement edges in game coordinates using the fitted road geometry. Convert exterior coordinates with `GAME_TO_WGS` in `tools/terrain.py`. For the original park intersection use its projected grid transform. Keep through sidewalks, curbs and ramps with streets. Give the site its interior grounds, paths and structures. Check gaps before assigning them to a site. Missing data can look like open ground.
4. Build the site, refresh its source index and check the preview. For example, from the repository root run

   ```sh
   just exteriors site-triangle-plaza
   cp target/game/site-triangle-plaza/parcel-index.json parcels/us/ga/bibb/site-triangle-plaza/
   just preview --check --parcel site-triangle-plaza
   just terrain-check
   ```

   For Washington Park run `uv run --project tools --locked python tools/export.py` and copy `target/game/parcel-index.json` into its pack. Run `just build` to verify the staged catalog, GIS and website.

## Coverage rules

An explicit boundary takes precedence over county geometry. Invalid or missing declared files fail the export. Undeclared exteriors keep their county or model-extent fallback. A model extent is an envelope around geometry and can change as objects move.

Terrain triangles, elevation masks and contours use the site polygon. Exterior terrain defaults to grass. Set optional `terrain_color` to three linear RGB bytes for other ground materials. The polygon also drives the map outline and native hit testing. The catalog publishes `site-boundary` as a GIS asset.

The exporter leaves scenery geometry intact. Check for overlapping finished paving, duplicate furniture, cracks and height changes where the site meets its neighbors. A projecting cornice or umbrella can extend beyond the ground boundary.

## Review neighboring scenes

After exporting the relevant packs, assemble a local scene with nearby streets or named neighbors. The review command links the original files under `target/site-review/` and places each pack using its own game origin. It prints the preview command. The corridor option selects street packs whose bounds intersect the site or a 10 m margin.

```sh
just roads
uv run --project tools --locked python tools/site_review.py site-poplar-park-first-st --corridor poplar
uv run --project tools --locked python tools/site_review.py Q073-0648 --corridor poplar
just exteriors site-triangle-plaza R073-0240 R073-0239 R073-0238 R073-0237
uv run --project tools --locked python tools/site_review.py site-triangle-plaza R073-0240 R073-0239 R073-0238 R073-0237
just preview target/site-review/site-triangle-plaza/scene.json
```
