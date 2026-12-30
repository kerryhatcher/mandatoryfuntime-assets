# Hosting reusable game assets and GIS data

**Washington Park pilot and roadmap · 29 December 2026**

See the [README](../README.md) for implemented features. The pilot builds the Washington Park scene, reusable objects and GIS layers. Additional generators and a browsable Pages site remain future work.

Use [mandatoryfuntime-assets](https://github.com/kerryhatcher/mandatoryfuntime-assets) for editable sources, export recipes, metadata and review. Publish versioned downloads on GitHub Releases. Give each place a catalog page with a preview, map extent, credits and separate **Game**, **GIS** and **Source** downloads. A developer should be able to reuse just the footbridge. A mapper should be able to examine the ground beneath it without installing the game.

## Package and crate boundaries

Give each parcel its own asset package and release history. Keep Rust crates in a shared Cargo workspace. Adding a parcel that uses existing generators requires only data and a manifest. Consumers can open the published files without Cargo or access to PostGIS.

- **Parcel packages** live under `parcels/<country>/<state>/<county>/<parcel-id>/`. Washington Park uses `parcels/us/ga/bibb/Q073-0648/`. Keep its manifest, credits, license files, source, models, textures, GIS data, terrain and previews together. Version the Game, GIS and Source downloads together for that parcel.
- **Shared assets** live under `shared/` by category, such as materials, vegetation and furniture. Pin each dependency by ID, version and checksum in the parcel manifest. Bundle the required files and credits in the downloadable packs so they work offline. A shared asset update leaves existing releases unchanged.
- **Rust tooling** lives under `crates/`. Start with shared types in `asset-core` and commands in `asset-cli`. Separate GIS extraction, model export and optional Bevy integration into `asset-gis`, `asset-export` and `asset-bevy` as those capabilities are implemented. Keep custom parcel generators as modules in the export crate until they have a reusable interface and an independent release need.

Use the namespaced parcel ID as the catalog key and the park name as a searchable alias. Preserve the original key if the county renumbers a parcel. For splits and mergers, record predecessor and successor IDs so old releases remain discoverable.

## On-demand downloads for games

Publish **`mft-assets`** from `crates/mft-assets/` as the engine-independent Rust library a game imports. Give it its own version and keep parcel versions in a small lockfile distributed with the game. Share the client with the CLI and the optional `asset-bevy` plugin. A game should be able to add a new park by updating its catalog without adding a Cargo dependency per park.

Use a bundled catalog and a writable per-user cache directory in a Tokio background task.

```rust
use mft_assets::AssetClient;

let assets = AssetClient::open(include_bytes!("catalog.json"), cache_dir)?;
let park = "us/ga/bibb/Q073-0648";
let bridge = assets.fetch(park, "bridge-01").await?;
load_model(bridge.path());
```

**Publish individual runtime files alongside the ZIPs.** For the pilot, upload the self-contained bridge GLB and park scene manifest as separate release assets. Index each by parcel ID, version and logical asset ID with its HTTPS URL, byte size, SHA-256, format, attribution and exact dependency list. Generate the lockfile from reviewed catalog entries. The game selects which assets to pin. Pinning costs only metadata until the first request. Keep GIS and Source downloads opt-in. If the number of files outgrows GitHub Releases, serve the same immutable files from object storage using the same client interface.

1. **Request.** Resolve the requested ID and its dependencies against the bundled lockfile. Return verified bundled or cached files immediately without a network check. Allow explicit prefetch for a nearby parcel or a planned route. Let the game choose when to prefetch.
2. **Download.** Combine concurrent requests for the same hash. Limit parallel downloads, enforce byte limits, support cancellation and retry transient errors with bounded backoff. Stream to a temporary file, verify size and SHA-256, then atomically move it into a cache keyed by hash. Never load partial or mismatched content.
3. **Use.** Return a handle that keeps files available until the loader releases them. Expose progress and distinguish missing IDs, offline cache misses, network failures, integrity errors and insufficient disk space. Evict least recently used unpinned files under a configurable disk budget. Preserve active handles and explicitly saved offline packs.
4. **Integrate.** In Bevy, poll background tasks and expose completed files through a cache-backed asset source for the existing AssetServer. Keep the current build-time map and ground as the offline base. For the pilot, swap only the park's bridge visual after loading succeeds. Keep collision stable and avoid drawing the bridge twice. Exclude restricted full-world rooms and their delivery mechanism from the public catalog.
5. **Update.** Adopt a new lockfile explicitly between sessions. Keep the prior lockfile and its pinned files for rollback. Never silently switch versions during play.

**Pilot acceptance test.** With an empty cache and a local HTTP fixture, request the Washington Park bridge twice concurrently. Assert one bridge GET and zero requests for the park scene, ZIPs, GIS or source files. Restart offline and load the cached bridge with zero requests. Test a missing asset offline, a truncated response, a wrong hash and a full disk. The game must remain responsive with its original visual available. Verify that loading a new version leaves the previous pinned version usable.

## First release — Washington Park, Macon, Georgia

Use the [game's Washington Park module](https://github.com/kerryhatcher/mandatoryfuntime/tree/4efa1650847b3f1777ecf293fd1416aa99fdca5e/src/world/parcels/washington_park) at College Street and Washington Avenue. The game's Q073-0648 matches county key Q0730648. Keep both as strings. A county parks name search returned a point for Booker T. Washington Park, a different place. Use the parcel polygon as the extraction boundary and label it as a tax parcel. Keep any independently documented park boundary separate.

The [field research](https://github.com/kerryhatcher/mandatoryfuntime/blob/4efa1650847b3f1777ecf293fd1416aa99fdca5e/docs/research/washington-park.md) describes a stream, crossings, fountain and reflecting pool. The county elevation model fills the reflecting pool to its rim and the game shows running water. Derive every terrain deliverable from the pinned game grid. Give the scene its own pool geometry and water surfaces. Tag reconstructed elements and date the observations behind them.

### Reproduce the local inventory

Run the [read-only check](washington-park-check.sql) from the repository root with the existing Podman container.

```sh
podman exec -i mandatoryfuntime-gis sh -c 'psql -X -v ON_ERROR_STOP=1 -U "${POSTGRES_USER:-postgres}" -d gis' < docs/washington-park-check.sql
```

| Local PostGIS source | Pilot observation | Export decision |
| --- | --- | --- |
| `county.parcels` | One valid multipolygon in EPSG:2240 | Preserve all parts and holes. Export only approved ID and geometry. |
| Game `data/ground/1m/x-1000_z0.bin` | Signed centimetres on a one-metre grid | Add GROUND_Y, clip triangles to the parcel and derive contours and the GeoTIFF from this same surface. |
| `property.assessor_buildings`, `osm.buildings`, `overture.buildings` | Zero intersections in each | Ship an empty footprints FeatureCollection and record the search scope. These counts describe database coverage. |

Counts above are a dated baseline. Investigate differences on refresh. Use a least-privilege read-only role for production extraction. Run locally in a consistent snapshot, select explicit fields and review the staged files. Never expose PostGIS to CI or publish database dumps, contacts, owner names, valuations, raw attribute blobs or private photo metadata.

## What each release contains

| Download | Contents |
| --- | --- |
| Game | `scene.json` and `intersection.json` group manifests, individual GLBs for bridge, bench and fountain where present, terrain mesh, reusable texture sets and placement JSON. Keep water, vegetation and optional collision shapes separate. |
| GIS | One RFC 7946 GeoJSON per vector layer, a projected GeoPackage with equivalent layers, a cloud-optimized GeoTIFF of game heights, and a style file for QGIS. Include parcels, building footprints, contours, paths, crossings, water and object anchors. Identify game-derived layers explicitly. |
| Source | Editable meshes or procedural recipes, texture inputs cleared for redistribution, sanitized spatial inputs where allowed, dependency lockfiles, build instructions and pinned upstream revisions. Document retrieval and checksums for external dependencies. |

Every ZIP includes a versioned `manifest.json`, `README.md`, `ATTRIBUTION.md` and applicable licenses. Make each ZIP independently usable. Include a preview and a short import example. Use plain relative paths and stable IDs such as `us/ga/bibb/Q073-0648/bridge-01`. Keep IDs stable across geometry changes. Link the GLB node, placement record and GIS feature with the same ID. Distinguish a reusable model from each placed instance.

The manifest schema should require pack ID, version, schema version, source revision, bounds, files with roles, sizes and SHA-256 hashes of payloads, dependencies, license per file, author, source URL, acquisition date, processing steps and accuracy notes. Record whether each feature is surveyed, traced, inferred or fictional. Include model dimensions, pivot, texture scale and triangle counts. Store spatial metadata and transforms with the pack. Put ZIP checksums outside the ZIP in the release catalog.

### Common export rules

1. **Models.** Start with the game's procedural geometry at the pinned revision. Write a small Rust exporter to capture final meshes, transforms and materials before rendering or batching loses object identity. Bake custom shader effects into portable textures where possible. Use [glTF 2.0](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html), metres, right-handed Y-up, applied scale and local ground-contact pivots. Supply UVs, normals and tangents. Use ordinary PBR materials with no required engine extensions. Document optional LODs, collisions and animation clips separately.
2. **Textures.** Export standalone tileable PNGs with real-world repeat dimensions, sRGB base color and linear roughness, metallic, occlusion and normal maps as applicable. Document channel packing and normal orientation. Check the game's relief maps before converting them. Retain height as a separate map. Give every reusable prop its own embedded materials.
3. **Vectors.** Keep the Macon GeoPackage in NAD83 / Georgia West (EPSG:2240, US survey feet). Transform [GeoJSON](https://www.rfc-editor.org/rfc/rfc7946#section-4) to WGS 84 longitude, latitude in decimal degrees. Keep elevations in named properties with units and datum. Validate rings, multipart features and IDs. For developed sites, retain whole buildings, link them to all overlapping parcels by positive area and record source IDs. Review conflicting outlines before selecting one. Test holes and a building spanning two lots with synthetic fixtures during the park pilot.
4. **Terrain.** Store game Y in metres with the source revision and ground offset. Use the game triangle diagonal for interpolation. Preserve the grid rotation in the GeoTIFF and mark pixels outside the parcel as NoData. Never substitute a county DEM or county contours.
5. **Placement.** Preserve game axes and center the park at game X,Z (−840, 400). Use the inverse transform from [the game](https://github.com/kerryhatcher/mandatoryfuntime/blob/4efa1650847b3f1777ecf293fd1416aa99fdca5e/tools/usgs.py) and a local affine transform to EPSG:2240. Check the approximation against all four crop corners. Store the bridge transform, origin and projection in placement.json.

## Rights and contributions

Keep the repository's [MIT license](../LICENSE) for tooling. Propose CC0 for new original art when contributors agree, or CC BY 4.0 with a named credit. Require contributors to identify sources and authorize redistribution and modification. Review rights for photos, textures, public art, county layers and derived meshes separately. Hold back anything with unresolved terms. A local copy is insufficient evidence of permission.

Follow the [game's source ledger](https://github.com/kerryhatcher/mandatoryfuntime/blob/4efa1650847b3f1777ecf293fd1416aa99fdca5e/ASSETS.md#map-data) for OSM and Microsoft-derived databases. Preserve ODbL notices, attribution and applicable database sharing requirements. Check [OSM's guidance](https://www.openstreetmap.org/copyright) and the actual source release for each layer. Keep datasets with different terms separately downloadable and trace derivatives across packs. Require a reviewer to approve the rights ledger before publishing.

## Delivery sequence and acceptance tests

1. **Define the contract.** Add `schemas/`, `parcels/us/ga/bibb/Q073-0648/`, `tools/` and `tests/fixtures/`. Store small editable files and recipes in Git. Attach large versioned source archives to releases. Pin the game commit and snapshot checksums. Confirm county boundary terms and game height metadata first.
2. **Build the GIS pack locally.** Run the inventory, create a sanitized snapshot, then generate both vector formats and the terrain raster. In QGIS compare feature IDs, overlay contours, check raster coverage inside the boundary and inspect the pool discrepancy. Require valid geometry and an explicit empty building layer.
3. **Build the game pack.** Export the bridge first, then assemble the park. Run the Khronos glTF Validator. Import the bridge alone and the full scene offline in Bevy and Godot. Verify dimensions, materials, orientation, paths, bridge clearance and downhill flow. Round-trip the control points through the exported transforms within 5 cm horizontally as a numerical test. Report source accuracy separately.
4. **Build the runtime client.** Run the on-demand pilot tests above in a small Rust consumer and check the visual swap in Bevy.
5. **Publish a release.** Test the packaged crate, rebuild the game assets from source, validate the model and GIS outputs and test downloads on each pull request. The publish job runs only on matching tag pushes. It verifies checksums before creating the public GitHub Release.
6. **Make releases discoverable.** Generate GitHub Pages and `catalog.json` from published manifests. Filter by place, bounds, type, license and version. Offer a generated lockfile and an optional offline bundle. Keep previous versions for rollback. Issue a new version for corrections and a major version for breaking changes to IDs, pivots or schemas.

Keep individual archives below [GitHub's 2 GiB release-file limit](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases#storage-and-bandwidth-quotas). Split larger areas into indexed tiles. Add object storage for large rasters or direct range reads when needed, retaining the same catalog and checksums. After the park passes, test a developed parcel with verified footprints before scaling to neighborhood packs.
