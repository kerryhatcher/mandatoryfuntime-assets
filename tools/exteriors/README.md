# Macon exterior parcels

From the repository root, rebuild a single parcel and inspect its group with the group-aware previewer.

```sh
uv run --project tools --locked python tools/exteriors/export.py site-christ-episcopal-church
cargo run --locked -p mft-preview -- --check target/game/site-christ-episcopal-church/scene.json
```

Omit the ID to build all converted parcels. Each source directory includes a manifest, a schema 1 index, and one or both of `exterior.npz` and `grounds.npz`. Each NumPy archive contains positions in metres relative to the indexed pivot, unit normals, linear RGBA bytes and triangle indices. The exporter builds independent GLBs and a group with their placements. It reads each GLB back and checks the node and triangle count.

These are static mesh snapshots. They retain the game's exterior batches, closed outer doors, window backing and modelled paving. Shader effects and transparency are approximated with opaque vertex colours. No room layers, collision data, generic terrain or county survey polygons are included. Bounds enclose the meshes. A shared map building can appear in multiple frontage parcels. Sites with no recorded number use a stable `site-` key. The park, library and post office (including its garage) have separate recipes.

## Refresh from game source

```sh
python3 tools/exteriors/snapshot.py ../mandatoryfuntime
uv run --project tools --locked python tools/exteriors/convert.py MODULE
```

Use the module listed in the manifest. Snapshot compiles the pinned MIT game in a disposable checkout under `target/import` using its normal native build dependencies. It resumes by skipping existing captures in `target/import/raw`. Move a capture aside before refreshing it. Conversion deliberately requires an absent destination so move the old source folder aside before comparing revisions. Neither step modifies the game checkout.

Source models by Kerry Hatcher, [Mandatory Fun Time](https://github.com/kerryhatcher/mandatoryfuntime), MIT. See the pinned module for survey evidence and inferred details. Map data includes Macon-Bibb County GIS and [© OpenStreetMap contributors](https://www.openstreetmap.org/copyright) under ODbL 1.0.
