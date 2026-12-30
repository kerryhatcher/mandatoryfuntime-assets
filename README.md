# Mandatory Fun Time assets

Washington Park in Macon, Georgia is the first independently downloadable parcel for [Escape: The Moonlit Lab](https://github.com/kerryhatcher/mandatoryfuntime). The park scene combines game terrain, paths, stonework, bridges, stairs, benches, trees, sculptures, signs, a pump house, a stream, pools and a fountain. Individual GLBs share their IDs with scene nodes. Repeated details such as bank rocks are grouped. Materials approximate the game shaders and water is static. The surrounding city is outside this export.

## Inspect a model or walk a parcel

Run these commands from the checkout with stable Rust, just and uv. The viewer opens a native OpenGL window. It uses neither Bevy nor a running game.

```sh
just export
just preview bridge-01
just preview bench-01 fountain standing-stone
just preview --parcel Q073-0648
just preview --parcel Q073-0648 --node bridge-01
```

You start in flight looking down at 35.3° from a 45° diagonal with a perspective camera. The top bar records the eye position in metres and the camera angles for screenshots. A single file uses its original GLB coordinates, including when inspecting a node. Lists use the shared preview coordinates. Yaw runs from 0° facing −Z to 90° facing −X. Positive pitch looks up. Both mouse axes use the game's normal directions.

On Linux with Wayland, drag the top info bar to move between monitors. Press H to restore the bar if hidden. Drag the right or bottom edge to resize or use the minimize, maximize and close buttons at the top right.

Press **F3** to browse parcels and assets. Type a place, parcel ID, asset or node such as `Macon bench` or `stream.water`. Select a row and click **Load**, double-click the row, or press Enter. **Whole parcel** opens the complete scene. Loading a new selection frames it and updates the active feedback and MCP context.

The viewer watches the loaded GLBs. When running the checkout build against its own `target/game`, it also watches parcel inputs, Rust geometry and Python export code. Saving a change runs the full park export via uv in the background, refreshes SQLite and reloads the active models with the camera in place. Press Home to reframe. Failed builds keep the last good model visible. Press L for details and save the corrected source to retry. External packs and catalog downloads only watch GLBs.

| Control | Action |
| --- | --- |
| Hold left mouse and drag, or use arrow keys | Look around. Release the button to stop turning. |
| Scroll | Move forward or backward |
| WASD, Shift | Walk at 4 m/s or run at 8 m/s |
| Tap F twice within 350 ms | Take off or land |
| Space, C | Rise or descend in flight |
| Tab, I | Focus the next asset, toggle isolation |
| Home, G, H | Frame all assets, toggle the grid, toggle the overlay |
| 1 | Toggle material textures. Vertex colors and lighting remain visible. |
| 2 | Toggle water and waterfall surfaces. Banks, bridges and basins stay visible. |
| Ctrl+C | Quit from the terminal or the main viewport and finish any submitted save. |
| F3 | Search and load a parcel or asset. Esc closes search. |
| F4 | Browse nearby walk photos or adjust the placed photo |
| Click, Shift-click | Select a whole object, add or remove another object |
| Shift-drag | Paint terrain, paths or water. Use Shift+Alt-drag to paint any mesh. |
| Backspace, Esc | Remove the last mark or clear all marks in the viewport |
| P | Capture the preview and write feedback with all marked targets |
| R | Reload now |
| L | Search the current preview’s logs |
| Esc | Stop an agent path, cancel a drag, close log search or discard the feedback draft. Use the window close button to quit. |

The HUD and MCP `get_state` show both display switches. The number pad also works. Washington Park exports water as `<asset>.water` child nodes in the parcel and individual GLBs. These surfaces have no physics in the preview and do not act as floors. Run `just export` to regenerate older models that combine water and stonework.

Models in a list stand side by side at their original scale. A parcel loads its complete `scene.glb` with internal placements intact. The viewer translates each whole model onto a common display floor. Walking follows the terrain, paths, steps and crossings in the park. Other models use their highest mesh surface, with a flat fallback outside. The viewer does not simulate the game’s walls, restricted areas or separate collision geometry.

### Parcel index

Each source parcel includes a versioned `parcel-index.json` beside its manifest. Schema 1 stores the manifest under `parcel`, WGS 84 bounds in west, south, east, north order, and `nodes` with local IDs, kinds, GLB filenames, parent IDs and scene pivots in metres. The root is `scene`. Child water nodes share their parent's GLB. Run `just export` after source changes and copy the generated index from `target/game` back beside the source manifest when it changes. Release checks compare both copies. The game ZIP and catalog carry the generated index.

The interactive viewer and feedback server scan `parcels/`, `dist` and `target/game` at startup. The viewer also indexes opened game packs and catalog indexes when available. Import other unpacked packs recursively to make them available for local loading. A source index alone supports search without the GLBs.

```sh
just preview --import-parcels parcels
just preview --search-parcels 'Washington AND node:"bridge-01"'
```

The MCP tool `search_parcels` accepts a `query` string using the same FTS5 syntax. Both return up to 50 ranked matches. Imports replace the included parcel IDs in one transaction and preserve other parcels and feedback. In `feedback.sqlite3`, `parcels.index_json` retains the original document, `parcel_nodes` uses the parcel and node IDs as a composite key, `parcel_edges` exposes directed containment links and `parcel_fts` indexes names, IDs, kinds and filenames.

```sql
SELECT p.name, e.source, e.relation, e.target, n.asset
FROM parcel_edges e
JOIN parcels p ON p.id = e.parcel_id
JOIN parcel_nodes n ON n.parcel_id = e.parcel_id AND n.id = e.target
WHERE e.source = 'stream';
```

## Match a field photo

Open `just preview --parcel Q073-0648`, press **F4**, and choose **Match park sign**. This places IMG_7110 against the model using the bottom left of the nameplate and the foot of the fan. The viewer aligns those landmarks in the sign plane and moves the photo 8 cm toward the viewer to avoid flicker. It keeps the original image proportions. Perspective and shape differences remain visible. **Restore sign match** returns to that alignment.

For other references, **F4** sorts the GIS walk photos by horizontal distance from your current camera. Browse the list or filter by number or date, then choose **Place at camera location**. The viewer converts EPSG:2240 coordinates through the local pack’s `placement.json`, uses the compass heading for yaw and starts the image center at eye height over the preview floor. GPS error is shown in metres. EXIF altitude, when available through ExifTool, is informational because the game has no sea-level datum.

Drag or type the X, Y and Z positions in metres and rotations in degrees. Adjust width and opacity, use **View photo** to move the camera to the front, or **To selection** to center the photo on the last clicked point. **Esc** closes the controls and keeps the photo in the scene. Press **F4** to edit again, change photos or remove it. Changing assets clears the reference.

Press **P** to include the image and pose in feedback. On submission, `reference.jpg` contains the selected image without EXIF. The report’s `photo_reference` retains its GIS identity, geocode, estimated accuracy, initial pose, sign match when applicable, adjusted pose and orientation axes. MCP `get_feedback` returns the reference alongside the screenshot. Treat both the report and its images as private.

This feature uses a single local game-pack model, the running `mandatoryfuntime-gis` Podman container and read-only access to `walks.photos`. The preview resolves object keys under `~/.cache/mandatoryfuntime/research` or `MFT_RESEARCH_DIR`. Photos stay outside the source tree and release packs.

## Report a change from the preview

Click a solid object to highlight it in teal. Shift-click more objects to include them in the same report. A plain click replaces all marks. A plain drag still turns the camera. Selection follows the named GLB node, so grouped bank rocks select together.

For several mounds, hold **Shift** and drag across one peak. Release the mouse, walk to the next peak, and repeat. Each orange stroke follows the visible surface where it started. **Backspace** removes the last mark. **Esc** in the viewport clears all marks. The editor shows the attachment counts. Cancelling the draft keeps the marks for revision. A successful save or model reload clears them.

1. Frame the problem and press **P**. The viewer captures only its own rendered image before opening the editor. Movement and reloads pause while you type. The screenshot includes the HUD if visible.
2. Describe the intended change. Click **Submit** to save a PNG and JSON with the text, camera pose, active assets, node, parcel and capture time. **Cancel** or **Esc** discards the draft. The viewer resumes while a worker saves the local report. Wait for the saved ID before starting another report. A failed write restores the draft for retry.
3. In an agent session in this repository, invoke [`$mft-feedback`](.agents/skills/mft-feedback/SKILL.md) for the newest pending report, or include the ID printed by the viewer. For example, `$mft-feedback research my latest report and plan a Herdr handoff`. The skill examines the image, code, relevant sources and documentation, asks clarifying questions and saves a plan. Choose a direct herdr-core implementation handoff or a GitHub issue. It records the destination after successful delivery.

All checkouts share a per-user feedback store under `$XDG_DATA_HOME/mft-preview`. If that variable is missing, empty or relative, the default is `~/.local/share/mft-preview`. The SQLite database `feedback.sqlite3` stores each submission in the `feedback` table with the message, full JSON, capture time, parcel, node, unique relative screenshot path, dimensions and file size. The viewer and MCP query this database. Keep IDs as text to preserve leading zeroes.

Each new report includes the display switches and a `diagnostics` snapshot from the captured frame. Inspect `capture_stack` for the render thread’s call stack, `state` for scene and movement settings, `metrics` for Linux resident memory, peak memory and thread count, and `logs` for up to 30 recent session events. Unavailable counters are null. The last 60 frames of `profile_ns` measure wall time in update, scene submission and UI work. They exclude buffer swaps, idle time and screenshot encoding. These samples do not measure GPU completion or provide a continuous CPU profile.

The interactive viewer sends a sampled frame every ten seconds and on **P** to the local OpenTelemetry collector using OTLP/HTTP protobuf. Find service `mft-preview` and the report’s `diagnostics.trace_id` in the collector’s trace destination. Each sample includes linked frame and phase spans, a fixed event name and timing and process gauges. Screenshot pixels, text, local logs, paths, camera data and stack frames stay local. Export is best effort with a bounded background queue. Set `OTEL_SDK_DISABLED=true` to disable it. The base URL defaults to `http://127.0.0.1:4318`. Only loopback HTTP values of `OTEL_EXPORTER_OTLP_ENDPOINT` are accepted. Configure downstream forwarding on the collector.

The screenshot includes visible highlights even with the HUD hidden. The report and MCP `get_feedback` include all marks under `annotations.targets`, even when off camera. Each entry identifies the asset, its index in `assets`, the raw glTF node, the object ID and a 3D hit point. A stroke adds sampled surface points in `points_m` and a 0.35 m brush radius in `radius_m`. Coordinates use the original GLB space before preview layout. The SQLite `feedback_targets` view exposes each mark with its report ID and zero-based ordinal.

The SQLite `camera` view joins to `feedback` by `id`. It exposes eye and feet XYZ, eye height above the feet, height above the viewer’s floor, floor Y, movement mode, direction, yaw, pitch, roll, projection, vertical field of view and clip distances. All distances are metres and angles are degrees. Outside the mesh the floor is the preview’s flat fallback. Older reports have NULL for missing values.

Each `reports/<id>/` folder contains `preview.png` and a recovery copy of `report.json`. The skill adds `plan.md` and `handoff.json`. Startup recovers complete reports missing from the index. Back up the whole app folder with the preview closed. Keep screenshots and local paths private unless you intend to share them.

To copy reports from a previous version, run `just preview --import-feedback .mft-feedback` from the old checkout. This also copies plans and handoff receipts for new IDs. Repeating the import skips matching submissions and leaves originals intact.

The viewer starts a loopback HTTP MCP server at `http://127.0.0.1:7880/mcp`. The game uses port 7879. The repository registers `mft-preview` in `.mcp.json`, `.codex/config.toml` and Antigravity’s `.agents/mcp_config.json`. Open a fresh agent session after starting the preview if your client loads project tools and skills at startup. Feedback tools include `list_feedback` and `get_feedback` with a string `id`. Local processes can read submitted reports and session logs and control the preview while its server is running. If port 7880 is busy, the viewer warns and keeps saving locally.

To serve existing submissions with the viewer closed, run `just preview --feedback-server` with the same XDG data directory. The skill can also read the files directly when MCP is unavailable.

### Move through a scene with MCP

Start `just preview --parcel Q073-0648`, then call `mft-preview` tools with these JSON arguments. For a second window use `--mcp-port 7881` and connect the client to that port. The feedback-only server cannot move an interactive window.

| Tool | Example arguments |
| --- | --- |
| `get_state` | `{}` |
| `teleport` | `{"mode":"fly","target":{"x":-16,"y":38,"z":-12,"yaw_deg":125,"pitch_deg":-35}}` |
| `follow_path` | `{"mode":"fly","speed_mps":12,"waypoints":[{"x":-14,"y":36,"z":-13},{"x":-13,"y":34,"z":-12,"yaw_deg":78,"pitch_deg":-30}]}` |
| `follow_path` | `{"mode":"walk","waypoints":[{"x":-14,"z":-12},{"x":-15,"z":-12,"pitch_deg":15}]}` |
| `stop_movement` | `{}` |
| `search_logs` | `{"query":"waypoint","level":"info","limit":20}` |

Use `get_state` to verify the scene and camera space first. Coordinates match the HUD and feedback reports. To revisit a screenshot, use the three components of `camera.eye_m` as x, y, z for a flying teleport and copy `yaw_deg` and `pitch_deg`. A walking teleport takes x and z only. Omitted teleport angles retain the current view. Pitch is limited to about ±80.21°.

Paths take 1–256 ordered points and begin at the current location. Walking snaps to the floor and follows it at 4 m/s by default (0.1–8). Flying uses eye altitude and defaults to 18 m/s (0.1–70). Flight paths maintain at least 4 cm of clearance over the floor. A flying teleport below that clearance is rejected. Travel follows straight segments with no wall avoidance. The player faces the travel direction, then applies optional angles on arrival. Poll `get_state` for `path.reached` and `path.total`. A null path means idle. Check the logs for completion or cancellation.

A valid new route or teleport replaces the previous route. Manual movement, Escape, opening either panel, reframing or a successful reload cancels a route. Movement requests are rejected during manual input or while either panel is open.

Press **L** to filter the latest 1,024 process-local events. The panel shows the newest 100 matches. MCP search accepts a case-insensitive substring of the message or source, an optional severity (`info`, `warn`, `error`) and a limit of 1–100 (default 30). Results are chronological. Without `after` you receive the latest matches. To page forward pass the last returned event’s `seq` as `after`. Check `oldest_seq` for evictions. This in-memory history resets on restart and excludes feedback text.

### Other inputs

```sh
# Any self-contained GLB, including a work in progress
just preview ./models/bench.glb
# One ID or file path per line. Paths resolve relative to the text file.
just preview --list models.txt
# An unpacked game.zip directory containing scene.glb
just preview --parcel ./washington-park
# A pinned catalog. Add --offline to use only the cache.
just preview --catalog catalog.json --parcel us/ga/bibb/Q073-0648 bridge-01
# Headless geometry checks for scripts and CI
just preview --check --parcel Q073-0648
```

Local IDs resolve under `target/game` after export, otherwise `dist`. Use `--dir` to choose a different pack. Catalog mode accepts asset IDs and the full parcel key. The preview currently loads static, self-contained GLBs with PNG or JPEG textures. You can also run `cargo install --locked --path crates/mft-preview` and substitute `mft-preview` for `just preview`.

## Reuse the movement controller

The viewer imports [mft-movement](crates/mft-movement/README.md). This independent Rust crate depends only on glam. It handles mouse look, keyboard turning, walking, sprinting, double taps, flight and landing. The host supplies input, elapsed time and ground height. See the crate README for a working example. The original game remains unchanged.

## Use the files

Choose a [tagged release](https://github.com/kerryhatcher/mandatoryfuntime-assets/releases) and verify its files against `SHA256SUMS`. Every runtime file is available individually. No Rust installation is needed for the ZIPs.

| File | Use |
| --- | --- |
| `game.zip` | Open `scene.glb` in a glTF 2.0 importer or reuse `bridge-01.glb`, `terrain.glb` and `grass.png` separately. |
| `gis.zip` | Open `park.gpkg` and `game-height.tif` in QGIS. Separate GeoJSON files contain the parcel, crossing, one-metre contours, object pivots, modeled pump house and an empty surveyed footprint layer. |
| `source.zip` | Rebuild the models and GIS layers from the extracted root with stable Rust installed using `uv run --project tools --locked python tools/export.py`. Results go to `target/game` and `target/gis`. |
| `catalog.json` | Pin URLs, byte counts, hashes, version and geographic bounds with your game. |
| `mft-assets-*.crate` | Packaged Rust source for the download client. |
| `mft-movement-*.crate` | Independent first-person controller. |
| `mft-preview-linux-x86_64.tar.gz` | Native viewer built by GitHub Actions on release tags. |

**All topography comes from the game's baked ground grid.** The GIS database supplies only the tax parcel boundary. The GeoTIFF stores game Y in metres, with −9999 outside the parcel. The grid includes the game's −0.05 m offset and excludes later runtime modifications such as basin cutouts. Use the data for game design and visualization. It has no survey vertical datum.

The scene is right-handed, Y-up, in metres. Add (−840, 400) to scene X,Z to recover game X,Z. The bridge origin is at the deck center, with +X along the crossing. In `placement.json` each object matrix is row-major for column vectors. Most pivots use the bottom center of the bounding box. The standalone terrain follows the parcel boundary. The scene extends to nearby park details and cuts out the stairs and basins. The six affine coefficients map scene X,Z to EPSG:2240 US survey feet as E = aX + bZ + c and N = dX + eZ + f. GeoJSON coordinates are WGS 84 longitude and latitude.

## Import the Rust client

Use the repository as a sibling checkout for local development. For a released version, replace the path with the Git URL and its exact tag. Use Rust 1.90 or later for the core client and current stable for Bevy.

```toml
[dependencies]
mft-assets = { path = "../mandatoryfuntime-assets/crates/mft-assets" }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

Copy the reviewed release catalog next to your Rust source. Run downloads on a Tokio runtime outside the render loop.

```rust
use mft_assets::AssetClient;

#[tokio::main]
async fn main() -> Result<(), mft_assets::Error> {
    let client = AssetClient::open(include_bytes!("catalog.json"), "cache/mft")?;
    let bridge = client.fetch("us/ga/bibb/Q073-0648", "bridge-01").await?;
    println!("{}", bridge.path().display());
    Ok(())
}
```

Use one client per dedicated writable cache. Keep the returned handle until the engine finishes reading. For Bevy 0.20.1 enable the `bevy` feature, register each pair from `client.bevy_sources()?` with `app.register_asset_source(name, source)` before adding DefaultPlugins, then load `client.bevy_path(&bridge)?.with_label("Scene0")` through AssetServer. The caller controls when to swap out the existing visual.

- `fetch_with_progress` reports received and total bytes. Dropping the future cancels it.
- `prefetch([west, south, east, north], "scene")` selects intersecting parcels in degrees.
- `Options` configures offline mode, a 1 GiB default cache budget, four concurrent transfers by default, pinned filenames and an optional bundle directory. Use `<sha256>.<format>` filenames for bundles and pins. Active handles and pins survive eviction. Reserve additional space for temporary downloads.
- Files are self-contained. The client accepts HTTPS release URLs and loopback HTTP for testing. It verifies the pinned size and SHA-256 before use. Review catalog changes with your game release.

## Build and release

Install stable Rust with rustfmt and Clippy, just, uv, Python 3.12 and GNU coreutils. From the workspace root run

```sh
just ci
just release v0.1.0
```

The second command builds into `dist/`, verifies checksums, rebuilds the game and GIS files from the source ZIP and runs the consumer against a temporary local server. The generated catalog always points to the corresponding GitHub release. Before a tag exists, use the local smoke test to exercise downloads.

[GitHub Actions](.github/workflows/release.yml) tests pull requests and main pushes. Pushing a matching tag builds the files, runs the same checks and creates a GitHub Release with the verified artifacts. Use `us-ga-bibb-Q073-0648-v0.1.0` for the parcel alone or `v0.1.0` for a coordinated crate and parcel release. Set the manifest version first. A coordinated tag also requires both library versions to match. Publishing to crates.io is separate.

The checked-in inputs suffice for CI. To refresh locally from the pinned game revision and Podman database, run `python3 tools/snapshot.py ../mandatoryfuntime` and review the crop hashes and boundary before updating the manifest. See the [hosting plan](docs/hosting-plan.md) and [credits](parcels/us/ga/bibb/Q073-0648/ATTRIBUTION.md).
