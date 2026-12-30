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

A model ID has three parts, `domain/family/variant`. In `lighting/posts/acorn`, the domain is the `lighting/` directory, the family is the [posts.rs](lighting/posts.rs) module and the variant is its `acorn` function. [mod.rs](mod.rs) exposes the modules to parcel recipes.

```text
shared/
├── README.md
├── catalog.json
├── mod.rs
├── furniture/
│   └── benches.rs     slatted
├── lighting/
│   └── posts.rs       acorn
├── utilities/
│   └── boxes.rs       paired
└── vegetation/
    ├── plants.rs      shrub, lilies
    └── trees.rs       broadleaf, palm, bare, sapling
```

## Exterior generators

The [standalone exterior exporter](../tools/exteriors/README.md) imports reusable building generators from [architecture](architecture/) and open space generators from [landscape](landscape/). Each parcel supplies its dimensions and placements. These modules assemble larger structures and do not require catalog entries for individual wall segments. Cataloged objects such as slatted benches use the same model IDs and recipes in both exporters.

## Use an existing model

Search the catalog first. In the parcel recipe, choose a unique local group name and call the variant. This example places a lamp at `at`, a position in game XZ metres inside the parcel's ground grid.

```rust
s.group("entrance-lamp");
crate::shared::lighting::posts::acorn(s, at);
```

Give each independently selectable object its own group. Keep parts together when they should be selected and reported as a unit. For example, the paired utility cabinets in Washington Park share the `utility-pole` group with the stones around their base.

## Grow the library

Choose the smallest change that describes the new object accurately. The current categories are a starting point.

| If you need… | Example | What to change |
| --- | --- | --- |
| Another placement | A taller broadleaf tree | Pass the desired height to the existing recipe. Keep the value in the parcel. |
| A new variant | A backless bench | Add `backless` to `furniture/benches.rs` and register `furniture/benches/backless`. |
| A new family | Picnic tables | Create `furniture/tables.rs`, expose `pub mod tables;` inside `furniture` in `mod.rs`, and add a variant such as `furniture/tables/picnic`. |
| A new domain | Traffic signs | Create `transport/signs.rs` and expose the new domain and family as shown below. |

For the traffic sign example, add this block to [mod.rs](mod.rs).

```rust
pub mod transport {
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
