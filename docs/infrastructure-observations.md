# Infrastructure observations

Run `just observations` to export the survey for QGIS without building any meshes. Load a package's `observations.geojson` from `target/gis`. For example, look at `target/gis/P082-0050/observations.geojson` and run `just preview --parcel P082-0050` to see the four surveyed roof units. Select `mb-bd0c4ca6cb` to inspect one of them.

The [inventory](../observations/index.json) records 4,157 IDs across 51 kinds. They come from 190 text files in `data/infrastructure` at game revision `2925ef0a275a4cbcfa629482e34d468643c5a0de`. Counts reflect that revision, including 576 kerbs, 313 fences, 349 yard lights and 146 railings. The street-device inventory has separate IDs. The importer never edits the game or uses its routing graph.

## Package ownership

Each ID has one owner. The owner's `observations.json` is the local input to its exporter. The aggregate inventory is a consistency check. Individual parcel and street builds can run without it, a GIS database or the game.

| Owners | Packages | Records |
| --- | ---: | ---: |
| Parcels and modeled sites | 554 | 3,651 |
| Road sections | 144 | 444 |
| Intersections | 26 | 54 |
| Outlying places | 2 | 8 |

Ownership is an editorial assignment. A line crossing a boundary stays whole. For the initial assignment we compared parcel and site coverage, distance to mesh vertices, source notes, matching objects and road surfaces. We checked roof heights near property boundaries and corrected shared sites by hand. A model extent alone gives no evidence of legal ownership. The two outlying places preserve observations beyond the modeled area without attaching them to distant buildings.

The source uses game X and Z in metres. The GeoJSON uses WGS 84 longitude and latitude. A closed fence stays a line. Polygon exterior rings wind counterclockwise. An ID is the GeoJSON feature ID. Properties retain the owner, revision, evidence basis, date, confidence, source Git blob and line. The optional `within` is uncertainty in metres. `note_ref` is a digest of the research reference. `has_label` records the presence of an inscription. Original text, photographs and research filenames stay outside these exports.

## Which observations draw meshes?

| Representation | Records | Meaning |
| --- | ---: | --- |
| `existing` | 360 | A local node already represents the observation. |
| `recipe` | 719 | A single local Rust file contains the complete coordinate sequence in either direction. Inspect the referenced recipe to confirm what it draws. |
| `nearby` | 2,202 | Mesh vertices are nearby. The object identity is uncertain. |
| `review` | 832 | Ownership is recorded. A reviewer still needs to compare the geometry. |
| `generate` | 36 | The Rust exporter adds one object with the observation ID. |
| `survey` | 8 | Outside the modeled area. GIS only. |

The review queue includes Washington Park’s rerouted east fence and the four earlier bench observations at Linwood Cemetery. The current memorial has three modeled benches.

Existing shared objects were matched one to one by kind and distance, within 1.25 m at most. Three Washington Park links were checked directly. A matching coordinate or a nearby vertex alone never triggers a new mesh. Recipe searches ignore comments and quoted strings, require consecutive points, and exclude matches in multiple files.

The [equipment generators](../shared/utilities/survey_equipment.rs) build 19 air conditioners, 14 vents, two cabinets and one yard light in 14 parcels. They use recorded dimensions where available and model defaults for unspecified dimensions. The details and orientation are approximations. Check these against the site before approving more placements.

The renderer samples the center, corners and edge midpoints of each padded footprint. A roof must be at least 2 m above terrain and level within 5 cm across those samples. A ground placement rejects surfaces more than 25 cm above terrain. Earlier instances participate in the checks. A conflict stops export and names the ID. Revisit that observation instead of bypassing the check. The model ID comes from the shared catalog. Its GLB and transform belong to the parcel, with the survey XZ as the horizontal pivot.

## Sharing and local reference

The game records conditions for reuse in `data/infrastructure/README.md`. The default export includes positions for 3,145 records whose complete basis is drawn from county aerials, USGS lidar, NAIP or owner observations. It keeps 1,012 other records as references with `withheld: true` and null GeoJSON geometry. This includes mixed sources, web and open photos, drawings, third-party GIS and OSM. New source categories default to withheld. None of the generated objects uses withheld coordinates.

For a local comparison with all positions, use a checkout containing the pinned Git revision.

```sh
just observation-inventory --source /mnt/storage/projects/mandatoryfuntime --private-gis
```

Open `target/private-observations/us/ga/bibb/P082-0050/observations.geojson` or the equivalent owner folder. Each includes the full local survey JSON. This ignored directory is for local review only. The release tools never read it. Regenerate after clearing `target`.

Public GIS layers accompany standalone parcel scenes and street sections. Washington Park uses the root of `target/gis`. Other parcels use their folders. Road, intersection and outlying layers use the family name followed by the local ID. The release step also builds `observations.zip` with the inventory and one layer per owner. The exporter rejects stale packaged layers.

## Refresh and review

1. Run `just observation-inventory` for offline checks. Add `--source /mnt/storage/projects/mandatoryfuntime` to compare all source rows, including withheld positions. This uses read-only Git commands.
2. For a revised source, update `REVISION` in `tools/observations.py`. Staging reads ownership from the previous inventory. Review additions, removals, coordinate changes and evidence. Preserve IDs and check the source's reuse guidance before changing the allowed bases.
3. Supply a JSON object of assignment overrides keyed by ID. Each value is an array of the package path, representation and local reference. The reference is a node for `existing`, the ID for `generate`, a relative Rust filename for `recipe`, or null otherwise. The importer requires explicit decisions for new IDs. Set an ID’s entire override to null to confirm its removal.

```json
{
  "mb-bd0c4ca6cb": ["parcels/us/ga/bibb/P082-0050", "generate", "mb-bd0c4ca6cb"]
}
```

4. Stage into an empty directory. Review changes before copying the affected observation files and inventory. Remove obsolete files if an owner loses its final row.

```sh
just observation-inventory --source /mnt/storage/projects/mandatoryfuntime \
  --stage target/survey-refresh --assignments target/assignments.json
```

5. Rebuild affected parcels with `just exteriors` and street sections with `just roads`. For a mesh change, compare the new parcel index with the checked-in index and retain only the intended additions or edits. Run `just preview --check --parcel P082-0050` with the affected ID. Repeat the inventory checks and run `just ci`.
