# Terminal Station railroad pilot

Open the station with the railroad in place. The viewer builds missing packs and watches the local recipes.

```sh
just preview --parcel terminal-station-site
```

This includes the Terminal Station exterior (`R073-0399`) and the bus station with the Poplar underpass (`site-macon-bus-station`). The context view is local. Each railroad download carries its own meshes and placement without any surrounding parcel dependencies.

## Inspect the trackwork

```sh
just preview --parcel terminal-station
just preview --parcel terminal-station --node rail-poplar-7
just preview --parcel rail-terminal-4
just preview --parcel rails-x0-z-1
just preview --parcel rails-x0-z0
```

The pilot covers 35 selectable sections from the Walnut Street bridges through the platforms and across Poplar to Z 500 in game metres. It follows the [migration plan](../docs/railroad-asset-plan.md).

| Section | Contents |
| --- | --- |
| `rail-walnut-west`, `rail-walnut-middle`, `rail-walnut-east` | Three bridge decks and their recorded piers |
| `rail-walnut-branch`, `rail-walnut-link` | Two short connections in the north throat |
| `rail-terminal-1` through `rail-terminal-8` | Individual platform tracks from Z 0 to 250 |
| Append `-north` or `-approach` | The section north of the platform track or its approach to Poplar |
| `rail-poplar-4`, `rail-poplar-7`, `rail-poplar-8` | Three tracks above the bus station's road structure |
| `rail-terminal-4-south`, `rail-terminal-7-south`, `rail-terminal-8-south` | Continuations to Z 500 |

The eight platform tracks use the historical layout from 1917. Their connections to the surveyed modern approaches follow the pinned game's interpretation. Five lines end before Poplar. These are static visual assets. No train movement or routing data is included.

## Build and verify

```sh
just railroads rail-terminal-4
just railroads rails-x0-z-1
just railroads terminal-station-site
just railroads --bundle
just preview --check --parcel terminal-station
node tools/validator/check.mjs --railroads
(cd dist/railroads && sha256sum -c SHA256SUMS)
```

Use `just railroads` for the full pilot without ZIPs. The output is under `target/game/railroads/`. Each section in `terminal-station/<section>/` contains a manifest, a scene, a railroad index, placement matrices, a wiki page and a GLB. The two tile scenes use the same section IDs and game positions. Choose one representation of a section when composing a world.

The bundle stages 35 standalone ZIPs, one corridor ZIP, two tile ZIPs, `railroads-network.json` and `SHA256SUMS` in `dist/railroads/`. Unpack a ZIP in an empty directory and pass its enclosed `scene.json` to `just preview`. The pilot has no automatic publication step. Install the validator once with `npm ci --prefix tools/validator --ignore-scripts` if needed.

## Data and mesh ownership

- [The index](us/ga/bibb/network.json) pins the revision, source hashes, original endpoints, section origins and owning tiles. Each JSONL line under [network](us/ga/bibb/network/) is a section ID and a recipe. Coordinates are game metres. The 1 km tile is determined by the section origin. Long lines preserve shared endpoints at the game's 250 m boundaries.
- [The Rust generator](../shared/railroads/track.rs) draws beds, sleepers, rails and decks. For ground sections, XZ defines the path and Y records the measured profile. The final height comes from the shared terrain sampler, which applies the [measured beds](../tools/exteriors/rust/data/track-fixes.txt) and parcel grading. Edit the surveyed input when changing a ground profile. Deck XYZ drives the raised mesh directly.
- The station keeps the platforms, sheds and passage roof. Tracks 1–5 carry the short solid runs over the passage. A two-metre transition brings the painted steel to the roof at each end. Rebuild the station and railroad together when upgrading older exports.
- The bus station owns the supporting deck. Its gravel sits below the rail ballast to clear tracks 7 and 8. The Poplar decks carry trackwork to the south bank beyond the road cut. Walnut West has a short overlap onto its approach. These landings are rendering adjustments recorded separately from the source endpoints.

## Refresh the reviewed data

The [importer](../tools/railroads/import_terminal.py) reads local copies of the game inputs. It selects the measured station lines and the six physical decks by their ordered endpoints. It resamples the original heights along five corrected bridge alignments. No game checkout or GIS cache is required.

```sh
python3 tools/railroads/import_terminal.py --out target/rail-review
diff -ru railroads/us/ga/bibb target/rail-review
```

Use a fresh staging directory. Review differences, update the importer for deliberate source changes, and run `just ci`. Regional lines, switch models and crossing equipment are outside this pilot.
