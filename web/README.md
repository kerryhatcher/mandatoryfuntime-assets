# Mandatory Fun asset registry

[The library](https://assets.mandatoryfun.org/) is an Astro build on Cloudflare Workers Static Assets. Directory URLs use trailing slashes. A missing page serves 404.html. The project has no server-side Worker or R2 binding. The separate R2 custom domain serves exact object keys under `https://cdn.mandatoryfun.org/<tag>/`.

The site copies a reviewed release catalog to [the discovery URL](https://assets.mandatoryfun.org/api/v1/catalog.json). The same JSON lives beside the files under the versioned CDN prefix. Pin that version in a game. Each asset has its original file size and SHA-256 digest. The GitHub release carries the original game and GIS packages plus a checksummed transport archive for the remaining parcels. The site catalog exposes each parcel, scene and individual model file at its own CDN URL. Games can load a single scene without downloading the archive.

## Build and test

Run these commands from the repository root with Rust, just, uv, Python 3.12+, Node 24, Chrome and a Vulkan driver installed. On Ubuntu, install `libvulkan1` and `mesa-vulkan-drivers` for software rendering. Set CHROME_PATH if needed.

| Command | Result |
| --- | --- |
| `just build` | Builds the full release, prepares an immutable CDN release in `web/release/`, renders thumbnails, builds the site in `web/dist/`, runs tests and a deployment dry run. No upload. |
| `just serve` | Serves the built site at http://127.0.0.1:4391/ and CDN at http://127.0.0.1:4392/ with local links and CORS. Override the ports with `just serve 4491 4492`. |
| `just registry v0.1.2` | Stages a new version of the registry from verified packages already in `dist/`. |
| `just verify` | Checks staged file hashes, matching catalogs, map placement and browser behavior. |
| `just deploy` | Uploads to production R2, verifies the CDN, deploys the site and checks live URLs. |
| `just deploy-cdn` | Uploads and checks the CDN only. |
| `just deploy-site` | Verifies that the matching catalog, checksums and map files are already live before switching the site. |
| `just verify-live` | Exercises the production library, scene preview and parcel map in Chrome. |

Use `just build` and `just serve` for local development. Local serving rewrites URLs in memory. The production artifacts stay unchanged. To deploy from a workstation, supply CLOUDFLARE_ACCOUNT_ID and CLOUDFLARE_API_TOKEN in the environment or use the existing Wrangler OAuth login and the repository account ID variable through an authenticated GitHub CLI. Local OAuth stays on the workstation. Use a credential scoped to this account with Worker deployment and R2 object access.

### Rendering device

The Python commands build the locked Rust extension in release mode on first use. Rust handles Vulkan rendering with wgpu 31, alpha-aware Lanczos3 resizing for thumbnails and tiles, and optional fast PNG encoding. Python prepares geometry, projects it, schedules blocks, manages the caches and writes WebP and publication PNG files.

- Set `MFT_RENDER_PROFILE=1` for p50 and p95 submit-to-readback latency. Devices with timestamp queries also report Vulkan pass times. Queued latency includes time waiting for the host to collect a frame.
- Use `MFT_PNG_MODE=fast` for local XYZ previews when larger files are acceptable. The default `publish` uses Pillow level 1. Switching modes invalidates the tile cache. Use a separate `--output` directory for experiments.
- The thumbnail cache lives in `target/thumbnail-cache.json`. The XYZ output directory stores block, parent and large-scene occupancy caches. Changes to the rendering algorithm require updating the relevant version keys. See the [measurements](../docs/rendering-performance.md).

| Setting | Behavior |
| --- | --- |
| `MFT_RENDER_DEVICE=auto` (default) | Prefer discrete then integrated GPUs and fall back to software Vulkan. |
| `MFT_RENDER_DEVICE=gpu` | Require hardware Vulkan. |
| `MFT_RENDER_DEVICE=cpu` | Require a software adapter such as Mesa lavapipe. CI uses this setting. |

The renderer prints its selected adapter. Run `MFT_RENDER_DEVICE=gpu just build` to require GPU rendering. Test the renderer independently from the repository root with `MFT_RENDER_DEVICE=cpu uv run --project tools --locked python -m unittest discover -s web -p test_vulkan_renderer.py`. Use `gpu` in the same command to exercise the hardware path. Cached map blocks can be reused across devices. To test a fresh pyramid without replacing the default one, pass `--output target/test-tiles` to `web/xyz_tiles.py` after staging imagery.

Thumbnails render the actual meshes with the solid palette. Selecting **Load 3D** fetches the selected GLB or assembles a group from its manifests and individual models using static glTF materials. The button estimates a cold load including required members. The manifest download contains only JSON. Runtime previews share digest-named textures and count each image once in the size estimate. Individual GLB downloads still embed the textures. For animated water and shader inspection use mft-preview. The map requires no external map service.

## Terrain

The CDN serves [parcel terrain and regional COGs](../docs/terrain.md). Each parcel page links to its elevation raster, contours and coverage polygon. The downloads page links to the regional index and individual tiles. Use `just terrain-verify` after staging to compare raster samples with the actual meshes.

## Parcel scenes

`just release` builds the core sites first, then runs `just parcel-scenes`. This exports each additional parcel and packages the scene manifest, separate GLBs, parcel index and wiki in `dist/parcel-scenes.zip`. Each scene retains the version from its own manifest. The registry expands the archive, checks the size and SHA-256 of every member and builds a parcel-only catalog. The legacy intersection stays in the original core packages. The Scenes filter, map and wiki all link to the same individual scene page.

When adding parcels or changing map imagery, stage a new registry release version. For example, restore verified package files and `SHA256SUMS` into `dist/`, run `just parcel-scenes`, then `just registry v0.1.2` and `just deploy`. Each published version is immutable. Individual parcel package versions remain recorded in the registry catalog. The CDN URL prefix is the registry release version alone.

Run `node tools/validator/check.mjs --registry` after staging to check all GLBs. The website tests check that each repository parcel has exactly one scene, valid member links, a thumbnail, and an article. Use `/?type=Scenes` to open the parcel list.

## Parcel map

The browser loads the map index, SVG street geometry, county boundaries and standard raster tiles from the versioned CDN release. The checkout defines map coverage and each parcel package carries a `parcel.geojson` file. Refresh county boundaries from the local GIS database with `python tools/parcel_boundaries.py`. The exporter matches county parcel IDs first and then uses spatial overlap for sites without matching IDs. The renderer verifies which county polygons overlap actual models before displaying outlines.

Satellite imagery uses transparent 256×256 PNG tiles in Web Mercator XYZ order (EPSG:3857, north-origin Y) at native zooms 10–23. `web/xyz_tiles.py` renders detailed views directly from staged geometry, then builds lower zoom levels by downsampling. Source fingerprints avoid regenerating unchanged high-resolution blocks. The build stages the standard files at `<catalog.base>/satellite/{z}/{x}/{y}.png`, with `tilejson.json` at the prefix root. Use the TileJSON `tiles` template in an XYZ raster layer in another map or GIS application. Sparse areas without modeled geometry have no image files.

The contours layer shows one-metre contours for a selected parcel or searches narrowed to ten sites or fewer. Model extents may overlap and represent the area covered by a model.

The website build packages the maps into a checksummed `map-xyz.zip`. Archives above 1.5 GiB are split into numbered parts starting at `map-xyz.zip.001`. Deployment verifies each part and rejoins them automatically. The CDN deployment expands it into independently addressable PNG tiles and GeoJSON files on R2. No satellite tiles or vector geometry are shipped with the website. For development, the Astro server serves tiles from `target/map-tiles` without publishing them. Run `uv run --project tools --locked python web/thumbs.py --map-only` to refresh all rendered map assets after staging updated scenes.

GitHub distributes the street network in `street-tiles.zip`. The deployment checks each tile against `roads-network.json` and publishes it separately on the CDN.

Road and junction packages listed in `roads-*.json` are rendered alongside parcel scenes. Street view uses projected mesh footprints, including placed shared assets. Satellite tiles use the full meshes and their game-space positions. Street packs can be inspected using Model outlines. The county boundary layer switches on at the 100 m scale and is independently toggleable. Optional **Model outlines** renders crisp SVG geometry at close zoom. Search by name, alias, address or ID, and open any parcel scene using its map popup. Use `?view=satellite` to link to the satellite view.

## Cloudflare releases

GitHub Actions builds and tests the CDN and website on main and pull requests. A supported release tag also publishes the GitHub release and the tested website archive. Configure **one** production path.

- Direct deployment uses a repository variable `CLOUDFLARE_ACCOUNT_ID` and an Actions secret `CLOUDFLARE_API_TOKEN` with Workers deployment and R2 edit permissions. Set the repository variable `CLOUDFLARE_R2_ACCESS_KEY_ID` to the account token ID. The tagged publish job uses the same token for S3 uploads and the Worker deployment. To use this path locally, install boto3 and set all three variables in the environment. This is the active production path. After rotating the credential, run `gh workflow run check-cloudflare.yml --ref main` to check Worker and bucket access without publishing. This read-only check also uses the secret.
- With no token secret, Actions advances [deploy-assets](https://github.com/kerryhatcher/mandatoryfuntime-assets/tree/deploy-assets) using GitHub’s built-in job token. Connect the branch to Workers Builds as described below. Cloudflare holds the deployment credential.

Both paths check the live catalog and map against the release. A disconnected deployment branch fails that check.

The deployment branch contains just the deployment scripts, locked npm dependencies and a generated `web/production.json`. The marker pins the tag and the SHA-256 hashes of the release checksum list and site archive. Its absence on the initial branch leaves the live preview untouched. The branch is independent of main. Restrict write access to trusted release maintainers and the publishing workflow.

### Optional Workers Builds connection

Connect the existing `mandatoryfun-assets` Worker to `kerryhatcher/mandatoryfuntime-assets` under Settings → Builds in [Cloudflare Workers Builds](https://developers.cloudflare.com/workers/ci-cd/builds/configuration/). Grant the GitHub integration access to this repository only. Use these settings.

| Setting | Value |
| --- | --- |
| Production branch | `deploy-assets` |
| Preview builds | Disabled |
| Root directory | `web` |
| Build command | `npm ci && python3 cloudflare.py build` |
| Deploy command | `python3 cloudflare.py deploy` |
| API token | Cloudflare-generated build token with Workers deployment and Workers R2 Storage edit permissions |
| Build variable | `CLOUDFLARE_ACCOUNT_ID` for the hosting account |
| Runtime | Node 24 and Python 3.12 or newer |

The build command fetches the public GitHub release, validates each file, checks the site catalog against the reconstructed CDN catalog and packages the static site. The deploy command uses the Cloudflare build token in the deployment environment. It uploads the checked files to the mandatoryfun-assets bucket before switching the static site. The site has no credentials or Worker runtime bindings. The R2 custom domain and browser CORS policy are provisioned separately. See cors.json for the applied policy.

Run `bash web/test-handoff.sh` from the repository root after a local build to exercise the handoff without credentials. The test checks both checksum and catalog failure paths and performs a deployment dry run. To retry a failed production deployment, rerun the same Workers Build. Different bytes at an existing object key require a new tag. Keep old prefixes available to pinned clients. The REST uploader handles files up to 300 MB each. Switch to multipart upload before exceeding that limit.
