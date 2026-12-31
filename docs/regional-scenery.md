# Building and inspecting regional scenery

Regional buildings and land cover are two independent sets of local packages. The build reads this checkout, including the existing map and elevation sources. The game checkout, GIS server and private appearance bucket are unnecessary. The [original plan](regional-buildings-and-land-cover.md) includes further release and visual review goals.

## Try downtown

From the repository root, use Rust, just and uv. The first run compiles the exterior generator and builds missing packages.

```sh
just preview
just preview --parcel buildings-x-1-z0
just preview --parcel landcover-x-1-z0
just preview --parcel region-downtown
```

The native map starts on **Parcels**. Choose **Buildings** or **Land cover** and search by signed tile ID. Each choice opens one tile. The website map has two independent overlays at zoom 16 and above. Select a footprint to see the feature key, owner tile, source file and line, and height or terrain sample. The website shows source outlines before cover masking. Ground Y is a nearby source elevation at an interior point, before grading, in game metres.

The downtown review contains the four one-kilometre squares around the game origin, nine authored sites, 60 street sections and 35 rail sections. It leaves other authored parcel locations open for their own models. Recompose the review to compare a selection. Repeat `--without` to omit more layers.

```sh
just region region-downtown --without sites --without rail
just preview --parcel region-downtown
just region region-downtown
```

The layer names are `sites`, `streets`, `rail`, `buildings` and `landcover`. Composition copies the selected assets locally. It cuts only the review copy of regional terrain where a fitted civic or explicit site surface takes over. It omits generic parcel terrain when regional ground is present. Recomposition without sites restores the original regional ground. Use the normal individual export commands to refresh existing context packages after editing their sources, then recompose. This is a static review preset. It does not stream sites as the camera moves.

## Export and verify

```sh
just region-inventory --check
just buildings buildings-x-1-z0
just landcover landcover-x-1-z0
just buildings building-1958b4dbbe292243 --bundle
just region --pilot --bundle
cargo build --release --locked -p mft-preview
just region-check --pilot --bundle --preview
```

A feature ID selects one feature in its own output directory. A building selection includes its attached raised parts. A raised part includes its supporting shell and siblings. Cover IDs select a visible mapped surface. Fully masked features remain in the GIS data and have no mesh to open.

For the whole region, allow several gigabytes for generated assets, temporary archives and local review copies, plus Rust build storage.

```sh
just region --all --bundle
just region-check --all --bundle --preview
```

The check compares files and placements, GLB streams and bounds, shared ground elevations and ZIP contents. With both flags it also extracts each ZIP into a fresh temporary directory and runs the headless viewer there. A full check verifies both complete indexes, hashes and spill lists. The routine CI suite uses small fixtures. Full generation, distribution and publication are separate steps. No regional upload runs as part of these recipes.

### Files in a package

- `target/game/<layer>/<id>/` contains the complete scene. Extract a ZIP and open its `scene.json` with `mft-preview`. No neighboring package, base terrain download, shared asset directory or external texture is required.
- `scene.json` is a flat `mft-group/1` leaf with one selectable member per building, visible mapped surface or 250 m base patch. This leaves a second level for mixed reviews. The manifest identifies the actual layer. The group format uses the existing `parcel` leaf kind.
- `placement.json` and scene member matrices translate pivot-relative, Y-up GLBs into the scene. Add the scene's `game_xz_origin` once to locate them in the world. `features.json` records absolute pivots, bounds, mesh hashes and triangle counts.
- `footprints.geojson` stores WGS84 outlines, source references and draw status. A copy goes to `target/gis/<layer>/<tile>/`. `manifest.json` records credits and provenance. Tile manifests also list masked features and neighboring cells touched by the geometry.
- `dist/buildings.json` and `dist/landcover.json` index full runs. To find scenery in a cell, include the cell's own ZIP and the owner IDs listed under its key in `neighbors`. Deduplicate by owner ID. A partial build writes a `-selection.json` index and uses the same ZIP filenames. Rebuild and verify the full set before distributing it. `--existing --bundle` repackages previously built outputs.

## Source changes

The [building inventory](../buildings/us/ga/bibb/index.json) and [cover inventory](../landcover/us/ga/bibb/index.json) pin 61 inputs at game revision `decc4d67`. JSONL rows refer to those files by name and one-based line. Native square and ordinal preserve building generation order. The owner is the floor of the fitted footprint's bounding-box midpoint in kilometres. Attached raised parts follow the supporting shell. A crossing structure belongs to one owner even if several tiles can see it.

1. After updating the local inputs and pinned revision, run `just region-inventory --stage target/region-refresh` with a new or empty destination.
2. Inspect `changes.jsonl` and the staged indexes and tiles. Each change gives the old and new row or a null side for an addition or deletion. IDs derive from the record text and occurrence, so inserting unrelated rows leaves IDs intact. Geometry edits need review.
3. To preserve an existing key after an edit, add an object with `sha256` (full digest of the new source line without its newline), `id` (original key) and `reason` to that layer's `overrides.json` array. Stage again. The inventory rejects stale, chained and colliding mappings. Resolve splits and joins by hand.
4. Adopt the reviewed indexes and tile directories together, removing obsolete rows. Run the inventory check and rebuild affected packages. A full rebuild is the safe choice after changing placements, occlusion, native ordering, elevation grids, materials or the generator. Automatic overlap matching and incremental dependency tracking remain future work.

## Local verification snapshot

| Layer | Source rows | ZIPs | GLBs | Triangles | ZIP bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Buildings | 50,387 | 294 | 49,312 | 17,295,630 | 409,079,849 |
| Land cover | 5,754 | 484 | 12,260 | 103,382,149 | 990,899,716 |

The [December 30 exterior backport](december-exterior-backport.md) changed the archive for `landcover-x-1-z0`. The other 483 land cover archives and all 294 building archives retained their previous hashes.

Building rows account for 680 detail matches, 220 additional anchors, 88 street fronts, 71 raised parts over replaced roofs, eight tank exclusions, two civic matches, two hand-built shells, one demolished structure, one site match, one garage and one duplicate. The remaining 49,312 include attached roof parts. Of 5,729 unique mapped areas, 193 are fully masked. The 5,536 visible surfaces accompany 6,724 base meshes across a 20.5 km square. The terrain check compares shared drawn edges at both resolutions with a 1 mm tolerance and preserves intentional cellar openings.

The four-square pilot has 412 building GLBs. The strict solid checker found open edges in all 412 combined render meshes, which include detail sheets. These are suitable for rendering. Closed structural solids, visual parity with the game shaders and a street-level review of all crossings remain unverified. Interiors, vehicle routing, additional rail corridors, trees and private appearance files are outside this export.

Credits include Kerry Hatcher (MIT), OpenStreetMap contributors and Microsoft building footprints (ODbL 1.0), USGS elevations and Macon-Bibb County GIS. Preserve attribution with distributions.
