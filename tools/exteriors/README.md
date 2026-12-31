# Macon exterior parcels

From the repository root, build and inspect a parcel with Rust and uv installed. The previewer builds a missing local exterior automatically. Use the first command to rebuild an existing pack.

```sh
just exteriors Q074-0171
just preview --check --parcel Q074-0171
just preview --parcel Q074-0171
```

Pass several IDs to build them together or omit the IDs to build all local exterior packs. The park, library and post office use the separate intersection recipes built by `just export`.

See [optional artwork, signage and names](../../docs/parcel-appearance.md) for the public layer format and private substitutions.

## Editing the shape

Start in the parcel's `geometry/mod.rs`. The module defines the site, evidence, measurements and drawing instructions. Its `PARCEL` can describe a house, a custom model, street fronts or open ground. The module name in `manifest.json` matches the entry in `rust/src/world/parcels.rs`. Keep the manifest ID, address and parcel numbers in sync. Sites without a recorded number use a stable `site-` key.

[Shared architecture](../../shared/architecture/) builds walls, roofs and façades. [Shared landscape code](../../shared/landscape/) builds parks and grounds. Slatted benches use [the same recipe as Washington Park](../../shared/furniture/benches.rs). Each gets its own node, placement and searchable model ID. The crate includes local map, pavement and elevation data for fitting the models to their surroundings. Grading rules run in the order in `world/mod.rs`. Some recipes reuse helpers from other parcels. Compiling the registry together lets shared street fronts use the same building footprint. A building can therefore appear in more than one frontage pack. No game checkout or Bevy installation is required.

The generator emits a separate [terrain mesh and GIS layers](../../docs/terrain.md) plus exterior and grounds batches, including window backing and closed doors. Some shells need floor outlines to locate the outside edges and openings. There is no separate room layer. Opaque vertex colours approximate glass and shader effects. Model bounds are not survey boundaries.

The Python exporter converts each batch group into a GLB, checks the node and triangle count after loading it, and writes the scene, placement, manifest and index under `target/game/<ID>/`. Copy the generated `parcel-index.json` back beside the source manifest when changing the bounds or pivots.

## Verification

`cargo test --locked --manifest-path tools/exteriors/rust/Cargo.toml` checks the registry against the manifests, door filtering and shared placements. Run `just exteriors` to exercise the mesh exporter for every recipe. Generated GLBs stay under `target/`.

For a new parcel, register its module in `rust/src/world/parcels.rs`, add its manifest, build it and copy its generated index into the parcel directory. Run `python3 tools/exteriors/wiki.py ID` to create the first wiki page. This command refuses to overwrite existing notes.

### Closed building solids

Run the strict topology check against the actual GLBs in `target/game`. Regenerate changed recipes first. The check reads existing files and cannot detect stale exports.

```sh
just exteriors site-att-georgia-ave
just exterior-check site-att-georgia-ave
# After a complete export, check every exterior and save all failures.
just exterior-check > target/exterior-solid-audit.txt
```

The command exits unsuccessfully for missing or defective models. It looks for exterior nodes, the library and post office shells that own interior layers, and additional exported `exterior.glb` files. Separate terrain, grounds, interiors and prop files are excluded. The output identifies the parcel and gives a sample triangle and edge endpoints in GLB-local metres for open and non-manifold edges.

The test welds identical positions across normal, UV and material seams without rounding or repairing gaps. Every edge must meet exactly two triangles in opposite directions. Each connected shell must have positive signed volume and Euler characteristic two. A sealed tunnel or courtyard also fails this strict no-through-hole rule. Separate closed buildings in a parcel are allowed. This topology check cannot detect arbitrary self-intersections or infer a missing wall between separately sealed objects.

Many existing exports include one-sided details in the exterior itself. Those details fail the same checks as an open wall or missing roof. Run `just exterior-check` explicitly for the asset audit. The `just ci` suite runs the checker’s regression fixtures without requiring a generated catalog.

## Sources

Adapted from Kerry Hatcher's [Mandatory Fun Time](https://github.com/kerryhatcher/mandatoryfuntime/tree/4efa1650847b3f1777ecf293fd1416aa99fdca5e) (MIT). See the individual recipes for measurements and inferences. Map inputs include Macon-Bibb County GIS and [© OpenStreetMap contributors](https://www.openstreetmap.org/copyright) under ODbL 1.0.
