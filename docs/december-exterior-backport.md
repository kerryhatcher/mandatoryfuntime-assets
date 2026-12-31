# December 30 exterior backport

The review compared game revisions `1fe22c34` and `f548ee41`. The changes below use the latter revision's public geometry and survey corrections. Package manifests retain their original import revisions. The regional inventory still identifies the map inputs separately.

| Area | Packages to inspect | What to check |
| --- | --- | --- |
| Washington Park | `Q073-0648` | College Street sign on both faces, stair wall and brick cap, landings, trees, fountain water and surface maps |
| Tattnall Square Park | `site-tattnall-square-park` | Two decks, tube and open slides, two swing bays, court spur, bottle filler, dog bowl and bike rack |
| Rosa Parks Square | `site-rosa-parks-square`, `Q074-0376` | Lawn and terrace outlines, step arc, stair landings, clipped pavers and shrub clearance |
| Forsyth and College | `Q073-0406`, `Q073-0416`, `site-college-st-753-hall`, `Q073-0250` | Fenced bank, both flights of steps, parking stripes, second play tower and level pool coping |
| Other corrections | `Q073-0271`, `Q074-0497`, `R073-0329` | Porch treads, fire connection, young trees and mulch |
| Streets | Poplar sections `13218318`, `13218361`, `81062762` and roads `81061808`, `osm-632116913`, `81084174` | Walk signal, directions, junction sign, speed and parking signs, College Street banners and the moved Cherry Street lamp |

The shared Rust recipes in [play_frame.rs](../shared/furniture/play_frame.rs) and [park_equipment.rs](../shared/furniture/park_equipment.rs) take placement from the authoring parcel. Each exported instance has its own GLB. The two banners belong to the same network section as county lamps 745 and 746. The Poplar importer skips lamp attachments, including the banner that falls within its clipping boundary.

## Public appearance

The [appearance contract](parcel-appearance.md) applies to the updated hospital boards, climbing sign, football mosaic, trail club sign, storefronts and auditorium plaque. The stadium keeps its red brick surround when artwork is disabled. At Second Street the solid awning fabric stays with the building. Replacement names, signs and artwork can be supplied independently.

Compare public and plain scenes with the following commands.

```sh
just exteriors Q073-0617 Q074-0475 site-five-star-stadium site-highland-hills-grounds Q074-0436 site-rehabilitation-hospital Q074-0418 site-city-auditorium
just preview --parcel site-five-star-stadium
just preview --parcel site-five-star-stadium --plain
```

## Local checks

Run the following from the assets repository. The last two checks use the complete regional data set and local archives. See [regional scenery](regional-scenery.md) for storage and inspection details.

```sh
just ci
uv run --project tools --locked python tools/export.py
just roads poplar
just roads streets-x-1-z0 streets-x0-z0
cargo build --release --locked -p mft-preview
just region-inventory --check
just region --all --bundle
just region-check --all --bundle --preview
```
