# Mandatory Fun Time assets

Washington Park, Washington Memorial Library and the College Street Post Office in Macon, Georgia are independently downloadable sites for [Escape: The Moonlit Lab](https://github.com/kerryhatcher/mandatoryfuntime). The park scene combines game terrain, paths, stonework, bridges, stairs, benches, trees, sculptures, signs, a pump house, a stream, pools and a fountain. Individual GLBs share their IDs with scene nodes. Repeated details such as bank rocks are grouped. The preview renders photo materials, procedural wear and animated water. Standard GLB viewers use PBR textures and static water. The surrounding city is outside this export.

[Browse the assets](https://assets.mandatoryfun.org/) · [Explore the parcel map](https://assets.mandatoryfun.org/map/) · [Download packages](https://assets.mandatoryfun.org/downloads/) · [Game catalog](https://assets.mandatoryfun.org/api/v1/catalog.json)

The [registry build and deployment guide](web/README.md) covers the Astro website and versioned R2 downloads. To try the park using the same catalog a game consumes, run these commands from the checkout.

```sh
curl -fsSL https://assets.mandatoryfun.org/api/v1/catalog.json -o target/park-catalog.json --create-dirs
just preview --catalog target/park-catalog.json --parcel us/ga/bibb/Q073-0648 scene
```

## Optional parcel appearance

Use `just preview --parcel Q074-0545 --plain` to hide artwork and signage. Use `--appearance` with a local directory or a separate signed catalog to substitute authorized artwork, signs and display names. See [parcel appearance files and private hosting](docs/parcel-appearance.md).

## Parcel wiki

Each parcel has a [Markdown wiki with YAML frontmatter](docs/parcel-wiki.md). Read the [park](parcels/us/ga/bibb/Q073-0648/wiki.md), [library](parcels/us/ga/bibb/Q073-0248/wiki.md) or [post office](parcels/us/ga/bibb/Q073-0606/wiki.md) article. The website builds a searchable directory at `/wiki/`. In the preview press **F3** and search for `Wesleyan Slide`, or run `just preview --search-parcels 'wiki:Bellamy'` from the checkout.

## Photography and textures

Kerry Hatcher’s personal photos included in these assets and textures derived from them are licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). See [photography credits and sample attribution](https://github.com/kerryhatcher/mandatoryfuntime-assets/blob/HEAD/surfaces/PHOTOGRAPHY.md). Code and shaders remain under MIT. See each parcel’s attribution for model and GIS credits.

## Pick a parcel on the map

Run `just preview` in the assets checkout. The native picker starts in downtown Macon. It reads the same parcel indexes, wiki entries and county outlines as the website, with local OpenStreetMap roads for context. It needs no web server or map downloads.

Drag to pan, scroll to zoom or choose **Show all** for the full area. Search by name, address, alias or parcel ID. Click a marker or list row to select it, then press **Enter** or click **Open preview**. The previewer builds missing scenes on first use. **F2** opens the map again. **Esc** returns to the current scene or exits if no scene is open.

## Terrain and GIS

See the [authored site boundary guide](docs/unparceled-sites.md) for Triangle Plaza and other places outside county parcels.

Each parcel includes a terrain mesh, compressed elevation GeoTIFF, contour GeoJSON and county boundary or labeled model extent. See [terrain generation and verification](docs/terrain.md) for the game height reference, regional downloads, QGIS usage and local commands.

Run `just observations` for package-local infrastructure GeoJSON. See [survey coverage, mesh placement and local access](docs/infrastructure-observations.md) for source restrictions and review status.

For the surrounding region, choose **Buildings** or **Land cover** in the picker. Run `just preview --parcel region-downtown` to fly over the combined downtown scene. See [regional scenery](docs/regional-scenery.md) for standalone packages, layer selection and verification.

## Preview the Terminal Station railroad

Open the [railroad pilot](railroads/README.md) with Terminal Station and the Poplar underpass, or inspect one of its 35 individual sections.

```sh
just preview --parcel terminal-station-site
just preview --parcel rail-terminal-7
```

## Preview a road or local exterior

Open a [Macon street section or tile](roads/README.md) from this checkout. The first example opens College Street. The second loads the surrounding tile. Run `just roads` to generate all 297 tiles, or use `just roads poplar` for the original corridor.

```sh
just preview --parcel road-636327883
just preview --parcel streets-x-1-z1
```

Preview the [Washington Avenue and Poplar Street corridor](roads/README.md) from Washington Memorial Library to Fifth Street. The first run builds 30 road segments and 30 junctions from this checkout. Use a TIGER edge or node ID to isolate one asset.

```sh
just preview --parcel poplar
just preview --parcel poplar --node road-81061810
just preview --parcel poplar --node intersection-13218318
```

Preview a local [exterior parcel](tools/exteriors/README.md) by ID. In this checkout, the previewer builds a missing pack from its Rust recipe on first use. To rebuild it explicitly, run `just exteriors` with the ID.

```sh
just exteriors Q074-0171
just preview --parcel Q074-0171
```

Run `just exteriors` to build all local exteriors. The full `just export` also builds the park intersection. Each exterior is published as its own downloadable scene. Use [Scenes](https://assets.mandatoryfun.org/?type=Scenes) for parcel previews and the [registry guide](web/README.md) for local builds and deployment. Run `just build` followed by `just serve` to exercise the site and CDN together.

## Inspect a model or walk a parcel

Run these commands from the checkout with stable Rust, just and uv. The viewer opens a native OpenGL window. It uses neither Bevy nor a running game.

```sh
just export
just preview intersection
just preview --parcel Q073-0248
just preview --parcel Q073-0606
just preview --parcel Q073-0606 postal-garage
just preview bridge-01
just preview bench-01 fountain standing-stone
just preview --parcel Q073-0648
just preview --parcel Q073-0648 --node bridge-01
```

**College Street and Washington Avenue** — `intersection` shows all three sites at their original game positions. Street rights-of-way between the parcels are open gaps. Use flight to cross them. Select a single site with `--parcel` or isolate a named model in the combined view with `just preview intersection --node library`.

| Site | Parcel ID | Example models |
| --- | --- | --- |
| Washington Park | `Q073-0648` | `bridge-01`, `fountain`, `stream` |
| Washington Memorial Library, 1180 Washington Avenue | `Q073-0248` or `Q073-0257` | `library`, `library-interior`, `library-paths` |
| US Post Office, 451 College Street | `Q073-0606` | `usps`, `usps-interior`, `usps-paths`, `postal-garage`, `postal-yard` |

The library spans two tax parcels. Its single catalog entry under `us/ga/bibb/Q073-0248` keeps both boundaries in GIS. The client also accepts `us/ga/bibb/Q073-0257`. Interiors include static fixtures and furnishings. The preview does not simulate doors or indoor navigation.

You start in flight looking down at 35.3° from a 45° diagonal with a perspective camera. The top bar records the eye position in metres and the camera angles for screenshots. A single file uses its original GLB coordinates, including when inspecting a node. Lists use the shared preview coordinates. Yaw runs from 0° facing −Z to 90° facing −X. Positive pitch looks up. Both mouse axes use the game's normal directions.

On Linux, if the graphics driver runs out of memory while opening the window, the preview retries once with Mesa software rendering when its EGL driver is installed. This can reduce the frame rate.

On Linux with Wayland, drag the top info bar to move between monitors. Press H to restore the bar if hidden. Drag the right or bottom edge to resize or use the minimize, maximize and close buttons at the top right.

Press **F3** to browse parcels and assets. Type a place, parcel ID, asset or node such as `Macon bench` or `stream.water`. Select a row and click **Load**, double-click the row, or press Enter. **Whole parcel** opens the complete scene. Loading a new selection frames it and updates the active feedback and MCP context.

The viewer watches loaded manifests and their selected GLBs. When running the checkout build against its own `target/game`, it also watches parcel inputs, Rust geometry and Python export code. Saving a change rebuilds the active exterior parcels or the park intersection via uv, refreshes SQLite and reloads the active models with the camera in place. Press Home to reframe. Failed builds keep the last good model visible. Press L for details and save the corrected source to retry. External packs and catalog downloads only watch GLBs.

| Control | Action |
| --- | --- |
| Hold left mouse and drag, or use arrow keys | Look around. Release the button to stop turning. |
| W / S in flight | Fly forward or backward at the same altitude. Hold the left mouse button to fly along your aim. Release it to fly level while keeping your view angle. |
| Scroll | Move forward or backward |
| WASD, Shift | Walk at 4 m/s or run at 8 m/s |
| Tap F twice within 350 ms | Take off or land |
| E or Space | Rise in flight |
| Q or C | Descend in flight |
| Tab, I | Focus the next asset, toggle isolation |
| Home, G, H | Frame all assets, toggle the grid, toggle the overlay |
| 1 | Switch the park between photo materials with animated water and its original solid palette. |
| 2 | Toggle water and waterfall surfaces. Banks, bridges and basins stay visible. |
| 3 | Load or unload optional interiors in the selected building, parcel or intersection. |
| 4 | Hide or show the exteriors of buildings with optional interiors. |
| Ctrl+C | Quit from the terminal or the main viewport and finish any submitted save. |
| F2 | Open the local parcel map in the assets checkout. |
| F3 | Search and load a parcel or asset. Esc closes search. |
| F4 | Browse nearby walk photos or adjust the placed photo |
| Click, Shift-click | Select a whole object, add or remove another object |
| Shift-drag | Paint terrain, paths or water. Use Shift+Alt-drag to paint any mesh. |
| Backspace, Esc | Remove the last mark or clear all marks in the viewport |
| P | Capture the preview and write feedback with all marked targets |
| R | Reload now |
| L | Search the current preview’s logs |
| Esc | Stop an agent path, cancel a drag, close log search or discard the feedback draft. Use the window close button to quit. |

The HUD and MCP `get_state` show both display switches. The number pad also works. Washington Park exports water as `<asset>.water` child nodes in the individual GLBs. These surfaces have no physics in the preview and do not act as floors. Run `just export` to regenerate older models that combine water and stonework.

Models in a list stand side by side at their original scale. A parcel assembles the individual GLBs listed in `scene.json` with their placements intact. The viewer translates each whole model onto a common display floor. Walking follows the terrain, paths, steps and crossings in the park. Other models use their highest mesh surface, with a flat fallback outside. The viewer does not simulate the game’s walls, restricted areas or separate collision geometry.

### Shared models

The [shared library](shared/README.md) organizes reusable geometry and data by domain, family and variant. In **F3**, try `acorn`, `utility boxes` or `vegetation/trees` to load a placement. With the CLI or MCP, use an FTS query such as `model:acorn`. The SQLite table `model_instances` links each shared ID to its parcel and node. Editing a shared recipe triggers a rebuild in the checkout preview.

The College Street Post Office has 35 independently selectable vehicles. Try `just preview --parcel Q073-0606 --node mail-van-01` or search imported parcels for `model:postal AND model:van`. See [street objects](roads/README.md#street-objects) for selecting fixtures and cars inside road sections.

### Parcel index

Each source parcel includes a versioned `parcel-index.json` beside its manifest. Schema 1 stores the manifest under `parcel`, WGS 84 bounds in west, south, east, north order, and `nodes` with local IDs, kinds, model or group filenames, parent IDs and scene pivots in metres. The root is `scene`. Child water nodes share their parent's GLB. Run `just export` after source changes and copy the generated index from `target/game` back beside the source manifest when it changes. Release checks compare both copies. The game ZIP and catalog carry the generated index.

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
# An unpacked game.zip directory containing scene.json
just preview --parcel ./washington-park
# A pinned catalog. Add --offline to use only the cache.
just preview --catalog catalog.json --parcel us/ga/bibb/Q073-0648 bridge-01
# Headless geometry checks for scripts and CI
just preview --check --parcel Q073-0648
```

Local IDs resolve under `target/game` after export, otherwise `dist`. Use `--dir` to choose a different pack. Catalog mode accepts asset IDs and the full parcel key. The preview loads self-contained GLBs with PNG or JPEG textures. For Washington Park it recognizes the bundled surface recipes and runs the GLSL port. You can also run `cargo install --locked --path crates/mft-preview` and substitute `mft-preview` for `just preview`.

## Reuse the movement controller

The viewer imports [mft-movement](crates/mft-movement/README.md). This independent Rust crate depends only on glam. It handles mouse look, keyboard turning, walking, sprinting, double taps, flight and landing. The host supplies input, elapsed time and ground height. See the crate README for a working example. The original game remains unchanged.

## Use the files

Choose a [tagged release](https://github.com/kerryhatcher/mandatoryfuntime-assets/releases) and verify its files against `SHA256SUMS`. Every runtime file is available individually. No Rust installation is needed for the ZIPs.

| File | Use |
| --- | --- |
| `game.zip` | Assemble `scene.json` with the included GLBs. Keep sibling image files with the models when importing. |
| `gis.zip` | Open `park.gpkg` and `game-height.tif` in QGIS. Separate GeoJSON files contain the parcel, crossing, one-metre contours, object pivots, modeled pump house and an empty surveyed footprint layer. |
| `surfaces.zip` | Original photo and packed relief JPEGs, material recipes, Bevy WESL source, portable WGSL and GLSL modules, and integration notes. Fetch the park asset ID `surfaces` for this kit. |
| `intersection.json` | Group of three parcel manifests in park coordinates. Available as `intersection` in the park catalog entry. |
| `Q073-0248-game.zip`, `Q073-0606-game.zip` | Library and USPS scenes, individual models, terrain and placement matrices. |
| `Q073-0248-gis.zip`, `Q073-0606-gis.zip` | Each contains `site.gpkg`, GeoJSON layers and a game-height GeoTIFF. Footprints are unions of modeled roof projections. The individual roof polygons include their game Y values. |
| `roads-poplar.zip`, `roads-poplar.json` | Whole street corridor and a download index for individual road and junction packs with SHA-256 hashes. |
| `source.zip` | Rebuild the models and GIS layers from the extracted root with stable Rust installed using `uv run --project tools --locked python tools/export.py`. Results go to `target/game` and `target/gis`. |
| `catalog.json` | Pin URLs, byte counts, hashes, version and geographic bounds with your game. |
| `mft-assets-*.crate` | Packaged Rust source for the download client. |
| `mft-movement-*.crate` | Independent first-person controller. |
| `mft-preview-linux-x86_64.tar.gz` | Native viewer built by GitHub Actions on release tags. |

The [surface kit](surfaces/README.md) explains the custom `_MFT_TINT` and `_MFT_POSITION` attributes. Preserve these floats when converting the models. The shaders use them to position textures, orient brickwork and animate water through bends and over falls. The native preview embeds its own shader and photo library. Rebuild the preview after editing the shader or original JPEGs. Downloaded assets cannot supply executable shader code.

**All topography comes from the game's baked ground grid.** The GIS database supplies only the tax parcel boundary. The GeoTIFF stores game Y in metres, with −9999 outside the parcel. The grid includes the game's −0.05 m offset and excludes later runtime modifications such as basin cutouts. Use the data for game design and visualization. It has no survey vertical datum.

The scene is right-handed, Y-up, in metres. Add `game_xz_origin` from the site’s `placement.json` to scene X,Z to recover game X,Z. The park and intersection use (−840, 400), the library (−850, 490), and USPS (−970, 395). The bridge origin is at the deck center, with +X along the crossing. In `placement.json` each object matrix is row-major for column vectors. Most pivots use the bottom center of the bounding box. The standalone terrain follows the parcel boundary. The scene extends to nearby park details and cuts out the stairs and basins. The six affine coefficients map scene X,Z to EPSG:2240 US survey feet as E = aX + bZ + c and N = dX + eZ + f. GeoJSON coordinates are WGS 84 longitude and latitude.

## Assemble groups on demand

The catalog IDs `intersection` and `scene` now refer to JSON. Each `mft-group/1` manifest lists direct `members`. Resolve each member’s `parcel` and `asset` in the same version of the catalog. Catalog `dependencies` lists those pairs for discovery. The intersection references three parcel manifests. Each parcel references individual GLBs. Optional interiors stay outside the dependency list.

Each member has a `node` name and a row-major 4×4 `matrix` acting on column vectors. Multiply the parcel matrix by the object matrix for intersection coordinates. To get game coordinates, add the root manifest’s `game_xz_origin` once. The `children` array identifies selectable nodes already inside a GLB. The `terrain` node uses the fitted `terrain-surface` model. The uncut `terrain.glb` remains available separately.

With an existing Rust client, fetch only the library shell at its intersection position.

```rust
let crossing = client.group("us/ga/bibb/Q073-0648", "intersection").await?;
for site in crossing.members.iter().filter(|m| m.node == "library") {
    let parcel = client.group(&site.parcel, &site.asset).await?;
    for part in parcel.members.iter().filter(|m| m.node == "library") {
        let shell = client.fetch(&part.parcel, &part.asset).await?;
        // Import shell.path() under site.matrix, then apply part.matrix locally.
    }
}
```

Use `Group::parse` for local JSON. For an offline intersection, extract the park game ZIP and put the neighboring game packs in `Q073-0248/` and `Q073-0606/` beneath it. The preview also accepts the flat release directory. Opening a whole group loads every required model. Use `just preview intersection --node usps` to load only the post office shell. A game can choose its own distance and eviction rules. The viewer and game client share texture files across members.

### Shared textures

The catalog keeps the original single-file GLB for direct downloads. Its optional `runtime` field identifies a smaller GLB that references sibling JPEG or PNG files named by SHA-256. Group members select these variants automatically. Each runtime GLB lists the images as catalog `dependencies`. Resolve those entries through the pinned catalog. The same image has one URL across parcels in a release. Asset handles keep the model and images together until the engine finishes reading them.

```rust
let tree = client.fetch_runtime("us/ga/bibb/Q073-0648", "tree-01").await?;
for image in tree.textures() {
    println!("{}", image.display());
}
// Pass tree.path() to the engine. Its glTF reader resolves the relative image URIs.
```

For a portable single-file copy use `client.fetch(parcel, "tree-01")` or the website’s GLB download. The offline game ZIP uses the lightweight GLBs under ordinary filenames and a matching local `scene.json`. Keep the images beside the models. The ZIP’s `manifest.json` lists the checksums for this layout. Texture credits remain in the glTF image metadata and the photography attribution file.

## Optional building interiors

A building must look complete from outside with no interior loaded. Keep walls, foundations, roofs, skylights, windows, frames and closed exterior doors in the base GLB. Keep internal partitions, furniture and fixtures in a separate `<building>-interior.glb`. Buildings without modeled rooms need only the base asset.

The standalone building, parcel scene and combined intersection omit the optional geometry. The library and USPS game ZIPs include the separate files for offline use. The combined intersection's interiors come from the two neighboring parcels. Download those through the catalog or keep the neighboring packs alongside the park in their parcel-ID folders.

```sh
just preview --parcel Q073-0248 library
just preview --parcel Q073-0606 --interiors
just preview --interiors intersection
just preview --parcel Q073-0248 library-interior
```

In the browser, load 3D and choose **Show interior** for each building. **Hide exterior** reveals the rooms for inspection. In the native viewer, **3** toggles all available interiors together and **4** independently toggles their shells. Press **3** then **4** to inspect rooms with the shells hidden. Press **3** again to hide both. Terrain and unrelated objects stay visible. Keep the parcel index alongside local models so the viewer can identify the shells. Closed doors are static. Use flight to inspect rooms.

The catalog entry's optional `interiors` list and `parcel-index.json` describe the attachment points. Each link identifies the source `parcel`, `asset`, `exterior` node and `translation_m`. Use identity rotation and unit scale. Parent the interior directly to its building at the local origin, or attach it to the selected model root with the listed translation. Apply only one of these transforms. Standalone shells and interiors share the same pivot. The scene and intersection use different origins.

```rust
let parcel = "us/ga/bibb/Q073-0248";
let shell = client.fetch(parcel, "library").await?;
// Discover available interiors without network requests.
for layer in client.interiors(parcel, "library")? {
    // Run this fetch when the player requests entry.
    let rooms = client.fetch(&layer.parcel, &layer.asset).await?;
    // Import rooms.path() under the shell and toggle that child's visibility.
}
```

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
- `prefetch([west, south, east, north], "scene")` fetches only the manifests of intersecting parcels in degrees.
- `Options` configures offline mode, a 1 GiB default cache budget, four concurrent transfers by default, pinned filenames and an optional bundle directory. Use `<sha256>.<format>` filenames for bundles and pins. Active handles and pins survive eviction. Reserve additional space for temporary downloads.
- Standalone downloads embed their images. Runtime GLBs use shared images. The client accepts HTTPS release URLs and loopback HTTP for testing. It verifies the pinned size and SHA-256 before use. Review catalog changes with your game release.

### Optional protected bucket

Keep the public bucket URLs in the pinned catalog. After authentication, pass
the protected HTTPS bucket prefix (ending in `/`), the server-approved
`Vec<ProtectedAsset>` and an async URL provider to the same client.

```rust
let client = AssetClient::open(&public_catalog, cache)?;
let session = client.with_protected(&bucket_prefix, authorized_assets, |object| {
    server.signed_get(object) // Future<Output = Option<String>>
})?;
let layers = session.interiors(parcel, shell)?;
for layer in layers {
    match session.fetch(&layer.parcel, &layer.asset).await? {
        mft_assets::Fetched::Public(asset) => load_file(asset),
        mft_assets::Fetched::Protected(bytes) => load_from_memory(bytes),
    }
}
```

The application supplies the server connection and loaders. Each protected
entry has a unique parcel/asset pair, an opaque object name, byte count,
lowercase SHA-256 digest and optional `attachments` to public assets.
Only `signage`, `artwork` and `names` may override an existing public asset,
and only for the exact canonical parcel.
The URL provider receives the object name and returns a fresh signed URL or
`None` on denial. Keep signing credentials on the server. The URL must match
the configured prefix and object exactly, plus a query string.

Use self-contained protected payloads. Public `fetch_runtime` variants still
use shared textures. Protected downloads bypass bundles and disk caches.
Drop the session and unload protected content on disconnect.

## Build and release

Install stable Rust with rustfmt and Clippy, just, uv, Python 3.12 and GNU coreutils. From the workspace root run

```sh
just ci
just release v0.1.1
```

The second command builds into `dist/`, verifies checksums, rebuilds the game and GIS files from the source ZIP and runs the consumer against a temporary local server. The generated catalog always points to the corresponding GitHub release. Before a tag exists, use the local smoke test to exercise downloads.

[GitHub Actions](.github/workflows/release.yml) tests pull requests and main pushes. Pushing a matching tag builds the files, runs the same checks and creates a GitHub Release with the verified artifacts. Use `v0.1.1` for a coordinated crate and parcel release. Site tags such as `us-ga-bibb-Q073-0606-v0.1.1` also build all sites together. Set all three manifest versions first. A coordinated tag also requires both library versions to match. Publishing to crates.io is separate.

The checked-in inputs suffice for CI. To refresh locally from the pinned game revision and Podman database, run `python3 tools/snapshot.py ../mandatoryfuntime` for the park and `python3 tools/sites.py ../mandatoryfuntime` for the library and USPS. Review the crop hashes and boundaries. See the [library credits](parcels/us/ga/bibb/Q073-0248/ATTRIBUTION.md) and [USPS credits](parcels/us/ga/bibb/Q073-0606/ATTRIBUTION.md). See the [hosting plan](docs/hosting-plan.md) and [credits](parcels/us/ga/bibb/Q073-0648/ATTRIBUTION.md).
