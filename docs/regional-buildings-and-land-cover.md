# Regional buildings and land cover for Macon

**Status** — This is the original design. The [implementation guide and local verification report](regional-scenery.md) cover the regional build, package format, downtown review and remaining release work.

The first deliverable is a downtown scene where a reviewer can fly from Washington Park past the library to Triangle Plaza and Terminal Station, then turn north toward the river. Buildings between authored parcels should stand on the same ground as their neighbors. Switching on the street, rail and parcel packages should add detail without a second shell, a buried sidewalk or a second water surface.

Ship **two independently downloadable layers**. Buildings contain static above-ground structures. Land cover contains the continuous ground mesh and mapped surfaces, including water. Consumers can load either layer, combine them or replace a regional feature with a more detailed asset.

Keep the game checkout read-only. Build from this repository with no game install, live GIS database, private bucket or network lookup. Exclude interiors, routing, gameplay, character logic and new protected artwork or names. Pedestrian paths and bridges, canopy, individual trees, utility structures and the rest of the rail network are separate projects. Preserve space for them in the layer order.

## 1. Baseline and pilot

The audit compared assets `content` at `5e4af787`, local assets `main` at `e0f384b0` and [game revision decc4d67](https://github.com/kerryhatcher/mandatoryfuntime/tree/decc4d67ec81fd87c8cdf830ba04ffa2431d54a7). All 61 [map input files](../tools/exteriors/rust/data/map/) match the game revision byte for byte. Record this match separately from the revision of each parcel and terrain source. Bring the latest local main into the implementation branch before coding and rerun the inventory if those inputs changed.

| Raw input | Records | Breakdown |
| --- | ---: | --- |
| Building outlines | 50,387 | 24,065 house, 15,547 hipped, 10,604 flat, 159 raised roof parts called towers, 11 church, 1 dome |
| Area outlines | 5,754 | 2,278 wood, 1,342 water, 523 grass, 453 lot, 426 park, 409 paved, 301 dirt, 22 pool |

These are **source records before filtering**. One building line and 25 area lines repeat exactly beyond their first occurrences. Preserve each occurrence in the inventory and review what it represents. The audit found valid, positive-area polygons in all 56,141 raw records. Revalidate after fitting, cutting and conversion.

### Start with four adjacent one-kilometre squares

Assign raw outlines by the midpoint of their XZ bounding box, using floor division by 1,000. The labels below give the signed tile indices. A crossing means part of the footprint extends outside the owning square.

| Build order | X, Z | Buildings | Areas | Crossing buildings | What to inspect |
| --- | --- | ---: | ---: | ---: | --- |
| 1 | −1, 0 | 521 | 76 | 38 | Washington Park, library, post office, dome and multi-part roofs, First Presbyterian courtyard |
| 2 | 0, 0 | 231 | 162 | 13 | Triangle Plaza at the seam, Cherry Street, Terminal Station, Poplar underpass and dense parking lots |
| 3 | −1, −1 | 200 | 87 | 5 | North edge of downtown, hillside houses, woods and water |
| 4 | 0, −1 | 79 | 110 | 4 | River corridor, Walnut rail approaches, raised roofs and the four-tile corner |
| **Pilot** | | **1,031** | **435** | **60** | All six building kinds and all eight cover classes occur in the raw pilot |

Start with both layers in square −1, 0. Add the eastern neighbor before expanding north so that ownership and seam failures surface early. Include a second, synthetic fixture for any shape eliminated by the authored-site rules, especially the only dome.

Regionally, 294 squares have raw buildings and 306 have raw areas, with 341 distinct squares in their union. **1,830 building outlines cross a kilometre boundary.** Three bounding-box centers fall exactly on a kilometre boundary. No raw area extends outside its owner square in this snapshot. These figures are reproducible by grouping the unmodified map text before the Rust parser fits outlines. They are a baseline for review, not output quotas.

## 2. Source inventory and ownership

Implement one inventory pass in the existing [exterior Rust crate](../tools/exteriors/rust/src/main.rs). Extend the parser to retain source identity alongside geometry. The [build script](../tools/exteriors/rust/build.rs) already sorts the inputs. Use this order and the original per-tile order throughout.

1. Record source file, line, raw digest, occurrence, shape kind, dimensions, original XZ coordinates, fitted bounds, native game tile and index in that tile. Keep source coordinates in metres. Apply the existing Cherry Street neighbor fit once.
2. Give each feature an immutable public ID, such as `building-<key>` or `cover-<key>`. Allocate keys from a source fingerprint and occurrence on first import. Keep a checked-in correspondence table. Match exact records first on refresh, then propose changed shapes using footprint overlap, type and height. Review ambiguous matches, splits, joins and removals. Retain a key when a reviewed feature moves or changes shape. Never use a file line, mutable tile number or randomized hash as the public identity.
3. Build an ownership report giving **one disposition per input**. For buildings use regional, owned by named asset, intentionally removed, duplicate of another key or pending review. For cover use rendered, partly masked, fully masked, duplicate or pending review. Retain all contributing source keys for merged fragments. Require a reason, evidence and owner or replacement ID for exceptions where applicable.
4. Keep corrections small and separate from imported data. Reject unknown keys, duplicate owners, cycles, stale expected digests and silently dropped records. A pilot may leave records outside its area pending. Require zero unresolved records affecting the released area, including features owned just across a seam.

### Building replacement rules

Reuse [the existing replacement logic](../tools/exteriors/rust/src/world/mod.rs) and expose the reason for each match. Compute eligibility against the complete map before selecting an output tile.

- Preserve the engine's detail anchors, additional replacement points, open-ground exception, raised parts over replaced roofs and hand-built outlines. Use an interior point of a triangulated footprint where the game does. A concave polygon's centroid can lie outside it.
- Cross-check every facade already emitted by [the parcel exporter](../tools/exteriors/rust/src/city/layers.rs). A parcel can own a mapped building through its street front without replacing the whole footprint through a detail anchor. Resolve multiple front owners explicitly. Keep existing parcel exports unchanged in the pilot.
- Include the separate civic exporter for Washington Park, the library and both post office buildings. Honor [the demolished administration building](../parcels/us/ga/bibb/Q074-0171/courtyard.json). Inspect manually drawn shells such as the Georgia Avenue utility building and Mulberry parking deck.
- Reproduce the game map's tank exclusions. Its `add_tanks` removes outlines containing tank centers before drawing buildings. Stage reviewed footprint exclusions from the pinned game inputs and record their source. Leave the actual tank models to the infrastructure project.
- Flag unexplained intersections with authored shells for visual review. A tax parcel, site polygon or model envelope alone cannot prove a building is replaced. Preserve independent sheds, neighboring shops and structures on large campuses.
- Keep raised parts with their supporting building when the relationship is known. Use the game's support-height logic and inspect ambiguous parents and isolated towers. For an authored parent verify its replacement includes the intended roof detail.

## 3. Coordinates and packages

Follow the [street tile layout](../tools/roads/network.py) and [railroad validation](../tools/railroads/export.py). Keep three scales distinct.

| Scale | Purpose |
| --- | --- |
| 2,500 m source files | Input organization and provenance only |
| 250 m native game squares | Draw order, random seed, neighboring geometry, terrain work and bounded mesh batches |
| 1,000 m distribution squares | Selection, preview, archives and incremental rebuilds |

Compute the owner from the fitted footprint bounds in game metres. Use the parent owner for an attached roof part. Keep a building whole, including projecting details. Index its **actual exported bounds** against all touched squares. A map query adds the owner to its load set and deduplicates by feature ID. A standalone tile contains every model it owns and lists spill-in owners as optional context. It must load offline on its own.

Cut continuous ground to tile edges. If a future cover polygon crosses a boundary, clip it into deterministic fragments sharing one feature ID and distinct fragment IDs. Agree on grid-edge vertices before converting to local floats. Use half-open ownership intervals, including for negative coordinates. Adjacent grounds share edge vertices and own disjoint triangle interiors.

### Proposed source and build layout

```text
buildings/us/ga/bibb/
  index.json
  tiles/buildings-x-1-z0.jsonl
  overrides.json
landcover/us/ga/bibb/
  index.json
  tiles/landcover-x-1-z0.jsonl
  overrides.json
tools/region/
  inventory.py   export.py   verify.py   test_region.py
tools/exteriors/rust/src/city/
  region.rs      region/buildings.rs    region/landcover.rs
target/game/{buildings,landcover}/<tile-id>/
target/gis/{buildings,landcover}/<tile-id>/
```

Each layer index records schema version, scope, pinned inputs and hashes, attribution, tile size, coverage and recipe digests. Each JSONL row references a local map record and records its key, owner, disposition and any adjustment. Keep one canonical copy of the coordinates in the existing map files. A refresh stages proposed changes outside tracked sources and reports changed IDs, bounds, owners and reasons before adoption.

Use tile center `[1000*x+500, 1000*z+500]` as the scene origin. Store Y-up positions in metres, preserve game Y, and apply the ground datum offset only through the existing sampler. Convert to WGS84 with [GAME_TO_WGS](../tools/terrain.py) for GIS. The three civic packages retain their existing fitted transforms.

- Give each layer tile a manifest, scene, placement table, feature index, WGS84 footprints, credits and all referenced GLBs. Index entries include feature and fragment IDs, owner, source class, model or material, game bounds, geographic bounds and mesh/node mapping.
- Use [mft-group/1](../crates/mft-assets/src/group.rs) with a leaf `parcel` scene per native batch and an `intersection` scene per tile. Manifest kinds identify the actual layer. Each member matrix places the child pivot relative to the parent. Apply the translation exactly once. Skip empty groups.
- Start with independently selectable building members inside each native batch. Group cover meshes by class within a batch and keep a triangle-to-feature lookup for inspection. Provide a single-feature export from the same recipe. Benchmark ZIP size, node count and decode time before changing batching. Never require one HTTP request per building to view a tile.
- Keep a mixed-layer review scene local. Flatten its leaf references to the supported two levels, preserving transforms. Existing parcels, street groups and rail packs remain independently loadable. No package may require a neighboring ZIP or external texture to decode its own geometry.

## 4. Generate the buildings in Rust

Use [game city.rs](https://github.com/kerryhatcher/mandatoryfuntime/blob/decc4d67ec81fd87c8cdf830ba04ffa2431d54a7/src/city.rs) functions `tile_plain` and `wall_colours` as the reference. The [local generator](../tools/exteriors/rust/src/city.rs) already has `map_building`, `foot_of_part`, roof types, windows, spires, domes and neighbor-height tests. Extend that generator with a regional entry point and keep the existing parcel path intact.

1. Retain the full neighborhood for foundation samples, supporting roofs, touching walls and facade occlusion. Include all relevant authored and mapped neighbors even when exporting just one feature. Index by overlap and compare the results with the source game's native tile neighborhood.
2. Port wall palette selection and inheritance. Compute colors in native tile order after game map corrections and **before** removing parcel-owned entries. Keep the game's tall-building rule, photographed facade colors, house palettes and roof-part inheritance.
3. Use the original tile seed and generation order. Compile a complete native batch before selecting its outputs. Capture or replay random draws consumed by earlier geometry when needed. Verify window lighting and material selections against a reference batch. Record any differences due to omitted game-only content explicitly.
4. Preserve footprint winding, grade at the walls, roof rise, raised-part bases, storey inference and the near-plaza detail threshold. Use the existing [street fronts](../tools/exteriors/rust/src/fronts.rs) and shared architectural primitives. Avoid importing a second copy of a building helper.
5. Collect geometry by stable feature key before localization. Keep any genuine optional labels and artwork under the [appearance contract](parcel-appearance.md). Regional background buildings should normally need neither. Never infer real business names from source comments or GIS labels.
6. Export a standalone feature and verify its placed vertices, color bytes, normals and material assignments agree with the corresponding tile member. Preserve a separate structural shell where possible so one-sided detail meshes can be audited independently.

## 5. Generate the ground and cover in Rust

Adapt only the base and area passes from the game's `tile_ground`. Use the [existing terrain inputs and transforms](terrain.md), [map sampler](../tools/exteriors/rust/src/map.rs), grid cutter and `Scene::paint`. The 146 regional elevation tiles are already here. Do not flatten water to an invented elevation or offset the sampled ground a second time.

| Source | Game material | Offset from graded Y |
| --- | --- | ---: |
| Continuous base | Lawn | −0.09 m |
| paved | Concrete | −0.08 m |
| dirt | Dirt | −0.07 m |
| park, wood, grass | Lawn | −0.06 m |
| water, pool | Water | −0.05 m |
| lot | Asphalt | −0.04 m |

Keep the source class even when several classes share a material. Wood means forest floor here. Trees will come from a later vegetation layer. Preserve the game's order below paths and ordinary sidewalks at −0.03 m and roads at −0.02 m. Retain surveyed street-specific offsets in the street exporter.

- **Base coverage.** Generate every native ground square in the requested extent, including squares with zero area records. For the regional build use the game's 82 × 82 native square grid spanning −10,250 to +10,250 m on each axis. Clip outer distribution tiles to that extent. Keep the game movement boundary out of the asset generator.
- **Terrain shape.** Preserve the graded 5 m and 1 m triangles, diagonals, normals, edge samples and existing ground cuts. Use shared world coordinates for clipping, then subtract the package pivot. Compare adjacent edges at all breakpoints, including changes in resolution. Generate no internal skirts between matching edges. Inspect residual height differences before considering any outer skirt.
- **Area composition.** Clip each class to the sampled terrain triangles. Resolve same-layer overlaps deterministically so no coplanar faces compete. Keep provenance for source records sharing a face. Preserve different-height layers and make water selectable. Test the existing vertex-color export against the source palette and document shader differences.
- **Authored sites.** Keep standalone regional terrain continuous except for deliberate game cuts. During mixed-scene assembly, choose one ground owner per patch. Clip the regional base and cover only where a loaded authored surface takes over. Preserve its holes. Use [explicit site boundaries](unparceled-sites.md) first, then verified actual ground coverage. A broad county parcel or model envelope must never erase unrelated water, roads or neighboring scenery. For ordinary parcels with a generic grass terrain node, prefer regional ground and retain the parcel's designed paving and grounds. Handle fitted civic meshes separately.
- **Streaming.** Store the mask and owner key separately from the standalone mesh. Apply or remove the regional cut and corresponding site mesh together when loading or unloading. For the pilot, produce preclipped local review meshes for a fixed set of loaded sites. Keep standalone ZIPs unchanged. Demonstrate the same result on reload before exposing dynamic switching.
- **Other layers.** No road decks, stripes, rail beds, signals, parked cars or paths are emitted a second time. Test Poplar, the Terminal Station passage and Washington Park's stream for buried openings and flicker. Report missing specialist geometry separately.

## 6. Build, inspect and distribute

Add proposed `just` recipes backed by `tools/region/`. Use a single Rust process per batch, with the existing binary mesh handoff and [GLB writer](../tools/exteriors/export.py). Keep selection independent of parcel manifest discovery. Put generated files under ignored output directories. The following commands are acceptance targets.

```sh
just region-inventory --check
just buildings buildings-x-1-z0
just landcover landcover-x-1-z0
just region --pilot
just region-check --pilot
just preview --check --parcel buildings-x-1-z0
just preview --check --parcel landcover-x-1-z0
just preview --parcel region-downtown
just region --all --bundle
just region-check --all
```

Extend the preview resolver, file watcher, map picker and web map with separate buildings and land-cover toggles. Picking a building shows its feature ID, type, height, source key and owner tile. Picking mapped cover shows its class and underlying elevation. Give authored parcels selection priority when both cover the hit. Keep the existing parcel opening and search behavior. Add a local downtown preset with shared origins, optional street and rail context, and visible tile edges for diagnosis.

Publish staged `buildings.json` and `landcover.json` indexes modeled on the street bundles. Include actual bounds, declared coverage, spill-in owners, object counts, archive URLs, byte sizes, hashes, schema versions and credits. Use sorted members, fixed ZIP metadata and relative filenames. Extract archives to an empty directory and verify without access to any checkout. Keep a partial rebuild in staging until all checks pass. Never replace a complete tile with a feature-only export.

Track input dependencies for each output. Include map corrections, neighboring occluders, native draw order, fitted site masks, source geometry, generator version, terrain and material definitions. A moved building invalidates the previous and new owner, affected visibility neighborhoods and intersecting search indexes. Rebuilding an unrelated square should leave these archives byte-identical.

## 7. Delivery sequence and exit criteria

Keep commits small on `content`. Include the failing regression case with every fix. The pilot is complete only when a clean checkout can reproduce and inspect it.

| Step | Commit scope | Evidence before advancing |
| --- | --- | --- |
| 1 | Inventory, provenance, IDs and coordinate fixtures | Reproduce the raw counts, repeated records, signed boundary cases and pilot inventory. Diff two refreshes and one edited fixture. |
| 2 | Replacement report and ownership exceptions | Resolve every pilot input and spill-in. Verify the courtyard, civic buildings, shared street fronts, raised parts, multiple structures on one lot and a tank exclusion fixture. |
| 3 | Building generator and single-feature selection | Build the first square. Compare all surviving shape types with the reference. Verify isolated, tiled and mixed placements and inspect the structural audit. |
| 4 | Base terrain, eight cover classes and masks | Build the same square. Check projected areas, cuts, offsets, normals, holes, masks and standalone coverage. Exercise absent classes with fixtures. |
| 5 | East neighbor, northern pair and preview | Inspect the four-tile corner, all shared edges and all 60 raw pilot crossings. Verify ownership after replacement. Capture overhead and street-level comparisons. |
| 6 | Offline bundles, picker and web integration | Validate extracted ZIPs and GIS, two-level groups, checksums, selection, cache invalidation, layer toggles and existing package regressions. |
| 7 | Regional expansion | Exercise an outer partial tile, a terrain-only tile, dense residential blocks and a river crossing. Then expand in deterministic rings and reconcile every input. |
| 8 | Release candidate | Run full local CI and a clean staged release. Record timings, size, coverage, outstanding deviations and credits. Keep publication and merging separate from generation. |

### Verification matrix

- **Inventory and identity.** Reject missing files, malformed rings, nonfinite coordinates, unknown classes, ambiguous ownership, stale overrides and wrong tile membership. Inserting an unrelated line must leave existing keys unchanged.
- **Buildings.** Cover all six kinds, adjoining walls, slopes, a tower above a replaced building, a concave plan and a footprint spanning four tiles. Compare a feature rebuilt alone, in a tile and in a region to within 1 mm in world space. Require finite vertices and normals, valid indices, positive triangle area and correct winding. Use the strict exterior checker added on local main for closed structural shell audits. Keep intentional detail sheets and genuine courtyard limitations visible in a separate report.
- **Land cover.** Compare projected triangle area to clipped source area by class and patch. Start with the existing terrain tolerance of `max(0.00001 m², 0.000001 × area)` before GLB quantization. Verify placed edge positions within 1 mm after round trip. Check mask holes, adjacent classes, repeated inputs, overlaps, edge-only contact, empty squares and fine/coarse transitions. Flag unexpected cracks and z-fighting.
- **Composition.** Toggle all contextual layers independently. Verify that the last loaded site leaving a square restores its underlying ground, and that a building reached from either side of a seam appears once. Check the same landmarks in the native viewer and website. Preserve default public appearance and ensure no private files enter bundles.
- **Distribution.** Reject absolute or escaping paths, duplicate nodes, corrupt archives, missing GLBs and inconsistent transforms. Validate glTF, unpack and headlessly load every tile, then compare two independent builds. Include small deterministic tests in `just ci` and keep full-region generation in the explicit release checks.
- **Cost and review.** Report per-layer wall time, peak memory, compressed bytes, triangle counts, member counts, cold preview load and warm rebuild time for the pilot and densest square. Measure before deciding whether to merge meshes or add levels of detail. Preserve feature selection and geometry comparisons through any optimization.

The release report should account for every source line, identify any accepted visual deviations and list the exact reviewed coverage. Do not label the pilot regional coverage. Keep attribution for Kerry Hatcher's MIT code, OpenStreetMap and Microsoft footprint data under ODbL, USGS elevations and applicable Macon-Bibb sources with each distribution.
