# Macon street assets

The street set covers the visible road map in the same game snapshot as the Washington Memorial Library to Fifth Street corridor. It contains 17,589 road sections and 6,335 intersection packs. This includes the 60 original corridor packs. The game engine and its vehicle routing graph are independent of these assets.

## Build and preview

```sh
just preview --parcel road-636327883
just preview --parcel streets-x-1-z1
just preview --parcel streets-x-1-z1 --node road-636327883
just roads 636327883
just roads streets-x-1-z1
just roads
```

The first example opens a section of College Street. In the checkout, missing scenes build on demand. Use `--check` for a headless load. Running `just roads` without IDs builds the entire street set. Use `just roads poplar` to build just the reviewed corridor.

Each one-kilometre tile owns the sections whose origins fall in that square. For example, `streets-x-1-z1` covers X from −1000 to 0 and Z from 1000 to 2000 metres. Sections may extend outside their square. Open `target/game/roads/<tile>/scene.json` or load a single child scene using its own placement. In a release, `roads-network.json` maps section IDs to names and lists membership, origin, byte count and SHA-256 for all 297 tile ZIPs. Use either the tiles or the separate Poplar downloads for the corridor to avoid drawing it twice.

## Street objects

Each section lists its surface and individual objects in `street-index.json`. Node names begin with the section ID so you can select them from the containing tile. A section selection loads the whole section. To inspect one lamp or car, append its local ID.

```sh
just preview --parcel poplar --node road-81061810-lamp-01
just preview --parcel poplar --node road-81062763-car-01
```

Use the member's asset name and placement matrix from `scene.json`. Matching meshes can share a file inside a section. A fully clipped surface may leave a visible fixture as the only member. Wires and connected spans stay with the street geometry.

## Section sources

- `roads/us/ga/bibb/network.json` lists sections by ID, with placement, source counts and reference data. `ways.json` preserves corresponding OSM highway tags and centre lines. TIGER edges use `road-<TLID>` and nodes use `intersection-<TNID>`. Streets identified by OSM alone use `road-osm-<way>`. The suffix `-approach` identifies geometry adjoining a reviewed Poplar pack.
- Each line in `{roads,intersections}/us/ga/bibb/network/<tile>.jsonl` is one editable recipe. The first field is its section ID. Remaining fields are arrays of material, layer and XZ outline, or object type, parameters and XZ positions. The Rust generator in `tools/exteriors/rust/src/city/network.rs` builds meshes on the game terrain, including kerbs, markings, crossings, footways, parked cars, lights, hydrants, street devices, elevated decks and piers.
- Section boundaries outside the reviewed corridor are automatic. The importer samples TIGER centre lines and junctions, fills gaps with OSM ways and cuts the drawn surfaces at the nearest reference boundaries. Nearby parallel roads, grade separations and short private drives may have approximate IDs. Reference lines never create new asphalt. Small fragments stay with a neighbouring surface. The bus station parcel supplies the Poplar railway underpass. Fully covered garage aisles have no exterior packs.
- Normal builds read the checked-in recipes. To refresh the network after reviewing the pinned game inputs, stage the output separately. The importer runs the local Rust generator with `--street-plan`, preserves the corridor and assigns remaining objects to sections. Compare the staged files to the checked-in data before replacing edits.

```sh
uv run --project tools --locked python tools/roads/import_network.py \
  --edges /path/to/tl_2025_13021_edges.zip \
  --osm ~/.cache/mandatoryfuntime/osm-2026-12-24/osm/highway.json \
  --out target/network-review
```

## Washington Avenue and Poplar Street

This Macon corridor starts at College Street beside Washington Memorial Library and ends at Fifth Street. The 2025 Census network calls the first four edges Washington Avenue, changing to Poplar Street at Spring Street Lane. At Cotton Avenue the network splits around the medians. It rejoins at Broadway, signed Martin Luther King Jr. Boulevard. Both carriageways, the short links at Cotton and Broadway, and the terminal junctions are included.

## Preview

From the assets checkout, run any of these commands. The first command builds the corridor on demand. The preview watches both road and junction sources.

```sh
just preview --parcel poplar
just preview --parcel poplar --node road-81061810
just preview --parcel poplar --node intersection-13219001
```

To build without a window, run `just roads poplar` for the entire corridor or give one or more numeric IDs. To preview a single pack without building its neighbors, use its directory.

```sh
just roads 81061810 13218318
just preview --parcel target/game/poplar/81061810
just preview --parcel target/game/poplar/13218318
```

The release index `roads-poplar.json` lists each downloadable `road-<TLID>.zip` and `intersection-<TNID>.zip` with its SHA-256 digest. The release archive `roads-poplar.zip` contains the whole tree. Extract it and open `poplar/scene.json` with `mft-preview`. Each numeric subdirectory also works on its own. Its GLB uses a local pivot. Apply the matrix in its scene and add the scene's X/Z origin to recover game coordinates. The corridor scene applies the difference between child and corridor origins. All distances are metres with Y up.

## Ownership

- `roads/us/ga/bibb/<TLID>/` holds one Census edge. Its manifest records the TIGER centerline in game coordinates and the original from/to node order. This order does not encode permitted travel.
- `intersections/us/ga/bibb/<TNID>/` holds one junction and lists the corridor edges that meet there. Some junctions have two nodes on opposite sides of a median. The packs include short side-street approaches only.
- `roads/us/ga/bibb/poplar.json` lists the edges and nodes, source digests and corresponding OpenStreetMap ways in their original direction. Read their tags for lane counts, one-way restrictions and other available details. The correspondence is many-to-many. These observations are not a turn-by-turn routing model.
- Each pack has an editable Rust recipe in `geometry/mod.rs`, a manifest and a short article. The same Rust terrain, mesh batches and GLB writer serve parcels and streets. For compatibility with the two-level preview format the outer group uses `intersection` and each child uses `parcel`. These are street assets with their own namespace and no tax parcel IDs.

## Geometry and sources

The [game snapshot](https://github.com/kerryhatcher/mandatoryfuntime/tree/4efa1650847b3f1777ecf293fd1416aa99fdca5e) supplies the road geometry. It uses Macon-Bibb County aerial tracing, the fitted map and the ground grid. The exporter follows the actual drawn streets even where the Census centerline differs. The cuts across those surfaces are editorial boundaries in game coordinates. Washington Avenue uses the fitted road width and measured sidewalk rows. Poplar uses the traced paving, islands, parking, stripes and crossings. The Rust recipes also place parked cars, lamps, poles, signals, covers and signs where present in the source. Wires leading outside the corridor are omitted. Building and median park parcels remain separate.

The street methods are adapted from the game's `src/city.rs`, `src/city/devices.rs` and `src/world/pavements.rs`. Code by Kerry Hatcher under MIT. Terrain and aerial data from Macon-Bibb County GIS and USGS. Network IDs and topology from [2025 Census TIGER/Line All Lines, Bibb County](https://www2.census.gov/geo/tiger/TIGER2025/EDGES/tl_2025_13021_edges.zip). Map data © [OpenStreetMap contributors](https://www.openstreetmap.org/copyright), available under the [Open Database License 1.0](https://opendatacommons.org/licenses/odbl/1-0/). The derived network data is available under the same license.

## Reimporting

Normal builds require no game checkout, network access to GIS services, or raw GIS files. To review a new import, supply the pinned game checkout, Census ZIP and the game's cached Overpass highways extract. The importer reads the map and pavement grids already vendored in this repository. Compare the staging tree with the checked-in recipes before replacing any hand edits.

```sh
uv run --project tools --locked python tools/roads/import_poplar.py \
  --game /mnt/storage/projects/mandatoryfuntime \
  --edges /path/to/tl_2025_13021_edges.zip \
  --osm ~/.cache/mandatoryfuntime/osm-2026-12-24/osm/highway.json \
  --out target/poplar-review
```
