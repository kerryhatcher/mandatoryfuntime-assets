# Terrain migration plan

1. Replace the shared elevation and railway tiles with tiled Zstandard Cloud Optimized GeoTIFFs. Keep integer centimetres, grid origins and the ordering of sparse railway squares. Reconstruct each original byte stream in the Rust build and verify its SHA-256 before embedding it.
2. Freeze county polygons for known exterior parcel IDs. Where coverage is missing, use the model extent and label it explicitly. Release builds must work without PostGIS.
3. Sample the game's final graded surface on a common metre lattice. Clip the height raster, mesh and contours to the same footprint. Keep the established terrain exports of the three original parcels compatible.
4. Publish terrain and GIS files through the existing catalog, checksums and CDN. Verify the migration, parcel outputs, website and release path before rollout.

## Using the terrain

Run these commands from the repository root.

| Command | Result |
| --- | --- |
| `just terrain-check` | Reconstruct the source grids and check their digests, georeferencing, masks and clipping behavior. |
| `just exteriors Q074-0489` | Generate one exterior, its terrain, scene, index and GIS layers. |
| `just preview --parcel Q074-0489 --node terrain` | Inspect the terrain alone. Omit the node option for the complete parcel. |
| `just export` | Generate all parcels, the original three sites and roads. |
| `just build` | Build the release files, CDN and website, including terrain verification. |
| `just terrain-verify` | Recheck the staged CDN in `web/release` against the GLBs. |
| `just serve` | Serve the site on port 4391 and the local CDN on 4392 with GeoTIFF range requests. |

Open `target/gis/Q074-0489/game-height.tif` in QGIS. The game files are under `target/game/Q074-0489/`. Washington Park uses the roots of `target/gis/` and `target/game/`. Tagged releases publish the parcel files individually. Resolve their URLs from the same version of `catalog.json`.

| Catalog asset | Meaning |
| --- | --- |
| `game-height` | Zstandard-compressed float32 COG, one sample per metre, NoData −9999. Pixel centres are game grid vertices. |
| `terrain` | Clipped glTF binary in metres. Use the scene's game XZ origin for placement. The original three scenes use a fitted surface with cutouts and also provide this uncut mesh. |
| `contours` | WGS84 GeoJSON sliced at whole metres from terrain triangles. A flat site can have an empty collection. |
| `parcel`, `site-boundary` or `model-extent` | County features, an [authored game footprint](unparceled-sites.md) or the model envelope. |

All elevations are game Y, with no physical vertical datum. The exterior sampler calls Rust `map::ground` after grading and uses `map::is_fine` to reproduce the 1 m and 5 m triangles. Interpolated metre samples on a coarse face add no survey detail. The original park, library and post office retain their pinned game crops, EPSG:2240 horizontal coordinates in US survey feet and existing terrain generator. Exterior and regional COGs use the rotated game grid in EPSG:4326. The affine transform preserves the game's sample positions without resampling north-up.

## Regional inputs and migration

The 146 COGs in `tools/exteriors/rust/data/ground/` hold the 1 m, 10 m, 100 m and sparse railway source grids. The downloads page links to the individual tiles and `regional-terrain.json` relative to the catalog base. Use the actual tile transform for position. Mask railway NoData first. For a raw signed integer sample, game Y in metres equals `sample * 0.01 - 0.05`. GIS clients that apply the band scale and offset already show this value.

The tile index records the original game grid headers, sparse square order and source hashes. Cargo decodes the lossless COGs into its build directory. A digest mismatch aborts the build. The three original parcel crops carry hashes pinned in their manifests. The six other site-specific inputs, including Bowden's mixed tree and elevation records, remain part of their Rust recipes. Cemetery placement tables and texture images are also unchanged.

To reproduce the one-time conversion, use a separate checkout of this asset repository before migration that contains the legacy files. Run `uv run --project tools --locked python tools/migrate_terrain.py --from-checkout /path/to/legacy-checkout`. Normal builds need neither that checkout nor the original game.

## County data

`tools/exteriors/boundaries.geojson` is a read-only snapshot from the Macon-Bibb County Government IT GIS parcel layer in local PostGIS, captured 2026-12-30. Run `just terrain-boundaries` with the `mandatoryfuntime-gis` container running to refresh it. Review changes and regenerate affected parcels and their source indexes. Release builds read only the checked-in snapshot.

Use county polygons only when every requested ID matches and the valid union intersects the model bounds. Otherwise use the model envelope rounded outward to whole game metres. The initial export covers 808 scenes with county data and 126 with model extents. Four requested IDs were unavailable in the local snapshot (`Q074-0462`, `Q074-0464`, `R073-0407`, `R073-0447`). Other sites lack a county ID. Model extents can overlap and are marked with dashed outlines.
