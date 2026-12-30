# Shared parcel assets

Use this library when the same kind of object can appear in several places. Define its shape, materials and reusable data once. Each parcel decides where to place it, how to orient it and which settings to use. A change to the shared definition reaches every parcel that uses it on the next export.

For example, Washington Park's two street lamps use one acorn lamp recipe. Each lamp has its own position and node ID, so a preview report can identify the exact lamp that needs attention. Exported parcels remain self-contained.

## What belongs here?

| Content | Where it belongs |
| --- | --- |
| Reusable geometry, dimensions, material choices and model-specific data | The relevant family under `shared/` |
| Stable model IDs and searchable descriptions | [catalog.json](catalog.json) |
| Coordinates, facing directions, local node IDs, site-specific adjustments and unique landmarks | The owning parcel under [parcels/](../parcels/) |
| Surface images used across models | [surfaces/](../surfaces/) |
| Generated GLBs and game packs | `target/game/` during local development |

## How the tree works

Model IDs use `domain/family/variant`. The [catalog](catalog.json) lists their searchable names. The civic exporter loads [mod.rs](mod.rs), while the exterior and street exporter includes the relevant modules directly. Some recipes use exporter-specific drawing APIs.

| Examples | Recipes |
| --- | --- |
| Passenger cars, postal vehicles, box trucks and buses | [cars](transport/cars.rs), [postal](transport/postal.rs), [fleet](transport/fleet.rs) |
| Slatted, cobble and log benches | [slatted](furniture/benches.rs), [outdoor seats](furniture/outdoor_seats.rs) |
| Bicycle racks, lanterns and planting | [outdoors](landscape/outdoors.rs) |
| Condensers, wheeled bins, tall acorn lamps and vending machines | [yard](landscape/yard.rs) |
| Twin-arm lights, bollards, litter bins and café tables | [Poplar parks](landscape/poplar_parks.rs) |
| Street lights, service covers, signs, poles and hydrants | [lights](lighting/street_lights.rs), [street devices](utilities/street_devices.rs) |
| Washington Park plants, trees, acorn lights and paired boxes | [plants](vegetation/plants.rs), [trees](vegetation/trees.rs), [posts](lighting/posts.rs), [boxes](utilities/boxes.rs) |

## Inspect a placement

```sh
just preview --parcel Q073-0606 --node mail-van-01
just preview --parcel Q073-0606 --node dock-truck-02
just preview --parcel R081-0038 --node bus-02
just preview --parcel poplar --node road-81061810-lamp-01
```

To search imported parcel indexes, use `model:postal AND model:van` or `model:condenser`. Street placements are listed separately in each section's `street-index.json`.

## Exterior generators

The [standalone exterior exporter](../tools/exteriors/README.md) imports reusable building generators from [architecture](architecture/) and open space generators from [landscape](landscape/). Each parcel supplies its dimensions and placements. These modules assemble larger structures and do not require catalog entries for individual wall segments. Cataloged objects such as slatted benches use the same model IDs and recipes in both exporters.

## Use an existing model

Search the catalog first. In the parcel recipe, choose a unique local group name and call the variant. This example places a lamp at `at`, a position in game XZ metres inside the parcel's ground grid.

```rust
s.group("entrance-lamp");
crate::shared::lighting::posts::acorn(s, at);
```

Give each independently selectable object its own group. Keep parts together when they should be selected and reported as a unit. For example, the paired utility cabinets in Washington Park share the `utility-pole` group with the stones around their base.

In the exterior exporter, `Scene::place` opens a new object and registers its model. Use `Scene::instance` when the called recipe already registers itself. Each family has a separate counter so inserting a car does not renumber a bench. Keep the choices that depend on the parent scene, such as the random car paint sample, outside the new object. The civic exporter takes an explicit local node ID and restores the previous group after drawing.

A model ID identifies a recipe. Each placement has a separate node ID. Standalone parcel downloads keep their own GLBs. In street packs, instances with the same model, topology, normals and vertex colours can reference a single GLB when pivot-relative vertices agree within one millimetre. Read each member's `asset` and `matrix` from `scene.json` to place it.

## Grow the library

Choose the smallest change that describes the new object accurately. The following examples use the civic exporter.

| If you need… | Example | What to change |
| --- | --- | --- |
| Another placement | A taller broadleaf tree | Pass the desired height to the existing recipe. Keep the value in the parcel. |
| A new variant | A backless bench | Add `backless` to `furniture/benches.rs` and register `furniture/benches/backless`. |
| A new family | Picnic tables | Create `furniture/tables.rs`, expose `pub mod tables;` inside `furniture` in `mod.rs`, and add a variant such as `furniture/tables/picnic`. |
| A new domain | Traffic signs | Create `transport/signs.rs` and expose the new domain and family as shown below. |

For the traffic sign example, extend the existing transport module in [mod.rs](mod.rs).

```rust
pub mod transport {
    pub mod cars;
    pub mod postal;
    pub mod signs;
}
```

Implement a `stop` function in `transport/signs.rs`. Inside it, call `s.shared_model("transport/signs/stop")` before drawing the geometry. Add the same ID to [catalog.json](catalog.json) with a descriptive label such as `Octagonal stop sign`. Follow [the lamp recipe](lighting/posts.rs) for a complete working pattern.

### When a family outgrows one file

Move the family module into a directory. For example, replace `vegetation/trees.rs` with `vegetation/trees/mod.rs`. Split the implementation into files such as `broadleaf.rs` and `palm.rs`, then re-export the existing functions from the family module. Keep family-specific reference data alongside those files. If several families need the same data, move it to their nearest common directory and document its units, source and consumers.

Keep published model IDs stable when reorganizing files. The preview uses them to connect placements across parcels. If an ID must change, update the recipe and catalog together, refresh all affected parcel indexes and check any saved queries that use the old ID.

The [source archive builder](../tools/release.py) currently includes `.rs`, `.json` and `.md` files under `shared/`. When introducing another format, add it to the archive list and verify that the unpacked source archive can rebuild the affected parcels.

## Verify a change

1. Run `just export` from the repository root. Copy each changed generated `parcel-index.json` from `target/game/` or its parcel subdirectory back beside the corresponding source manifest.
2. Check that the index lists the model under `shared_models` and that each placement has the expected `model` and local node ID.
3. Open the preview and press **F3**. Search by model ID or label, load a placement and check its scale, orientation and ground contact. When changing a shared recipe, inspect placements in other affected parcels too.
4. Run `cargo test --workspace --locked` to check indexing and search.

To find placements across imported parcels, run this query in the preview's `feedback.sqlite3` database. Replace the prefix to inspect another family.

```sql
SELECT model, parcel_id, node
FROM model_instances
WHERE model LIKE 'vegetation/trees/%'
ORDER BY model, parcel_id, node;
```
