# Macon railroad asset migration

## Goal and boundaries

Build the visible railroad in independent, editable sections. A user should be able to open one track, one bridge, a corridor or a square kilometre without installing the game. Work in the assets checkout. The game checkout is a read-only reference. Keep interiors, train movement, timetables, routing graphs and interactive crossing controls outside this project.

Follow the [street packages](../roads/README.md) for placement, distribution and preview. Give each physical track an identity, even where several tracks share a mapped corridor. Treat a bridge as its own section, with piers and girders owned exactly once. Keep bare former railroad bridges distinct from decks that carry rails.

## Source baseline

Pin the same game revision as the streets, `4efa1650847b3f1777ecf293fd1416aa99fdca5e`. The assets repository already carries the map, bridge and correction files under [the exterior inputs](../tools/exteriors/rust/data/). The terrain sampler reads the checked-in GeoTIFFs, including 71 high-resolution tiles alongside measured track. Preserve existing copyright, source and survey notes. Record source hashes on import and stage refreshes for review before replacing edited recipes.

| Pinned input or game code | What to preserve |
| --- | --- |
| `data/map/*.txt`, `src/map.rs` | Original OSM track fragments and 250 m game grid boundaries |
| `data/track-fixes.txt`, `src/world/trackbeds.rs` | Lifted lines, surveyed XYZ, replacement XZ, shifted decks, new spans, bare decks and graded ground |
| `data/bridges.txt`, `src/world/mod.rs` | Widths, profiles, pier positions, bank extensions, model-specific corrections and exclusions |
| `src/city.rs` | Bed, sleeper, rail, deck and pier drawing rules, including layer heights and ground cuts |
| `src/world/track_check.rs`, `data/track-faults.txt` | Measured-track checks and the baseline of known problems on unsurveyed lines |
| `docs/research/railroads-downtown.md` and parcel recipes | Bridge ownership, historical platform layout and survey qualifications |

The source inventory has 1,733 ground fragments. An endpoint-based audit of the corrections removes 127 ground fragments and adds 144 pieces, giving 1,750 ground pieces. It also gives 44 active decks and three bare decks. The resulting plan length is about 265.5 km including active bridges. These are preliminary geometry counts before final clipping, bank adjustments and packaging. Reconcile differences with the corrected game map before the regional release.

The local Bibb TIGER/Line extract has 342 rail edges. The cached FRA extracts contain 96 lines and 91 crossings. The downtown OSM extract has 343 active ways and 232 switch nodes. Coverage and dates differ. Use them to label or subdivide verified geometry. Store source IDs, dates, attribution and uncertain matches separately. Never infer a new track from a reference line or route tracks by nearest distance through a yard. A geographic intersection alone cannot establish an at-grade crossing.

## Section and package contract

1. Start with the game's corrected lines. Match lifted pieces and replacement decks by both ordered endpoints. Reject missing or ambiguous matches. Retain measured XYZ and separate grade data. Sample the final terrain for ground meshes, including parcel grading. Interpolate a shifted bridge height by fractional distance along its original profile. Keep the game's vertical datum and apply its offset once.
2. Split at bridge approaches, verified junctions, yard boundaries, significant crossings and natural ends. Use the game's existing 250 m grid breaks for longer runs. Preserve curve tangents and tie spacing when adding cuts. Avoid tiny slivers when a physical boundary is nearby. Record intentional dead ends and unresolved matches. Preserve a reviewed ID across data refreshes.
3. Check in a network index and one JSONL recipe per section grouped in tile files under `railroads/us/ga/bibb/network/`. Keep source references separate from output meshes. A normal build reads these recipes and local terrain without the game checkout, network access or a GIS cache.
4. Own each section in the one-kilometre square containing its origin, using floor division for negative X and Z. A section may extend outside its square. Keep one scene per section, with pivot-relative GLBs, manifest, placement matrices, railroad index, provenance and credits. Each GLB dependency travels inside its package. An aggregate uses the existing two-level scene format and references each child once.
5. Publish tile ZIPs and a `railroads-network.json` index with section membership, bounds, origins, byte counts and SHA-256. Also support standalone downloads of the reviewed pilot sections. A corridor and tiles are alternative views of the same section IDs. Consumers deduplicate by section ID.

## Pilot — Walnut Street through Terminal Station to south of Poplar

Use the three Walnut bridges, the approaches and branch, all eight platform tracks, the three Poplar spans and the three continuations to game Z 500. Track 4, 7 and 8 continue south. Tracks 1, 2, 3, 5 and 6 end before Poplar. Preserve the historical layout along the platforms, the surveyed modern approaches and the source's uncertainty at their joins. Use named IDs so an editor can identify a particular track without consulting GIS data.

| Boundary | Ownership and verification |
| --- | --- |
| Terminal Station, `R073-0399` | Parcel owns platforms, roofs and passage structure. Transfer the short rail and sleeper runs over the passage to their matching sections. Check continuity at both edges of the ground cut. |
| Poplar, `site-macon-bus-station` | Parcel owns the road, covered structure, walls and supporting deck. Keep only the railway surface and trackwork required above it. Inspect the three deck profiles and ensure the road is clear underneath. |
| Walnut Street | Keep the three independent rail decks and their recorded supports. Check both ends of each deck against the source. |
| Ocmulgee, `S072-0172` (regional phase) | Preserve the parcel's masonry, suppress duplicate girders and respect the measured deck elevation. |

## Delivery and acceptance

1. **Pilot inputs.** Produce a deterministic staged import, assert the reviewed tracks, bridge endpoints, piers and source revision, and test missing records. Capture original parcel outputs before moving geometry.
2. **Rust meshes.** Reuse the exterior terrain cutter, offset, bridge and batching routines. Keep reusable track geometry under `shared/railroads/`. Check the 3.4 m bed, 2.5 m sleepers on 0.9 m centres, and 0.09 m rails offset 0.72 m either side. Preserve the engine's tie phase on original source segments.
3. **Packaging and preview.** Build the corridor, individual sections and tiles. Provide on-demand preview, section selection and source watching. Load every section independently and together. Test unknown IDs, missing dependencies and packaging from a clean output directory. Validate GLBs, index coverage, placement and archive checksums.
4. **Review the pilot.** Overlay the station and bus station in game coordinates. Compare all eight tracks at the platforms, passage strips, bridge approaches and the three southern ends. Record source discrepancies separately from introduced errors. Run local CI before extending coverage.
5. **Regional import.** Port remaining map corrections, pier relocation, bank extensions, exclusions and bare bridges. Add FRA, OSM and TIGER reference matching and a reviewed exceptions file. Reconcile source counts, ownership and perimeter cuts. Stage regenerated data separately and review changes tile by tile.
6. **Regional QA and release.** Port the game's metre-by-metre checks for humps, grade, tilt and bends. Require measured lines to pass and reject new or worse faults elsewhere. Test joins across tile boundaries, validate every GLB and archive, add map selection, then integrate complete tiles into the release workflow. Publish only after review.

Keep commits on the content branch. Include regression coverage for fixes. The pilot is a limited corridor and should remain clearly labelled until regional coverage is verified.
