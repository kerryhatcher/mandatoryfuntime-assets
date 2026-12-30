# Mandatory Fun asset registry

[The library](https://assets.mandatoryfun.org/) is an Astro build on Cloudflare Workers Static Assets. Directory URLs use trailing slashes. A missing page serves 404.html. The project has no server-side Worker or R2 binding. The separate R2 custom domain serves exact object keys under `https://cdn.mandatoryfun.org/<tag>/`.

The site copies a reviewed release catalog to [the discovery URL](https://assets.mandatoryfun.org/api/v1/catalog.json). The same JSON lives beside the files under the versioned CDN prefix. Pin that version in a game. Each asset has its original file size and SHA-256 digest. The mirrored catalog and its checksums differ from the GitHub copies because the download hosts differ. Game and GIS payloads are byte-identical.

## Build and test

Run from the repository root with the game export tools, Node 24, Chrome, and an EGL implementation. On Linux, Mesa software rendering works with `LIBGL_ALWAYS_SOFTWARE=1`. For the first command, use a tag matching the parcel manifests. Skip it if the release is already built in dist.

```sh
just release v0.1.1
python3 web/release.py v0.1.1
uv run --project tools --locked --with moderngl==5.12.0 python web/thumbs.py
cd web
npm ci
npm run build
npm test
npm run deploy -- --dry-run
```

The browser test intercepts file requests with the staged release. Set CHROME_PATH for a nonstandard Chrome installation. To check production, run `LIVE_SITE=1 npm test`. Use `npm run dev` for layout work. The CDN accepts browser requests from the production site. Local 3D tests use the intercepted files.

Thumbnails render the actual meshes with the solid palette. Selecting **Load 3D** fetches the selected GLB or assembles a group from its manifests and individual models using static glTF materials. The button estimates a cold load including required members. The manifest download contains only JSON. Runtime previews share digest-named textures and count each image once in the size estimate. Individual GLB downloads still embed the textures. For animated water and shader inspection use mft-preview. The map requires no external map service. Street mode displays styled GIS and vector outlines derived from the scene meshes. Satellite mode uses north-up orthographic renders from the same exported scenes as mft-preview. The release workflow runs `thumbs.py` to generate both datasets and georeference them using the placement transform. Use `?view=satellite` to open the rendered mode.

## Parcel map

The site discovers every parcel with a manifest and reads its wiki and `parcel-index.json` at build time. New parcels appear on the next site build without waiting for a game release. To render additional local game exports for the development map, run `uv run --project tools --locked --with moderngl==5.12.0 python web/thumbs.py --local-dir target/game` from the repository root. The local imagery index is used in dev mode for parcels without a release render. After staging a newer release, run `uv run --project tools --locked --with moderngl==5.12.0 python web/thumbs.py --map-only` to render the entire published scene catalog without rebuilding thumbnails. Map images and street vectors are cached by scene and dependency hashes. A missing index, mismatched ID or invalid geographic extent fails the build.

The map uses `parcel.geojson` from each package, independently of the release catalog. Refresh county polygons from the local read-only GIS database with `python tools/parcel_boundaries.py`. The exporter matches county parcel IDs first, then intersects model extents for sites without matching IDs. The latter files identify overlapping county polygons as geographic context. An unmatched package has an empty FeatureCollection. At the 100 m scale or closer, the map fetches boundary files for modeled parcels intersecting the viewport, caches them, and removes boundaries as the view changes. For spatially associated sites, only polygons touched by actual model geometry appear. The County parcel boundaries checkbox toggles this layer independently in both map modes. The model extent frames search results. A model can span multiple tax parcels.

Search by name, alias, address or ID. Link to a model with `/map/?parcel=us/ga/bibb/Q074-0489` or share a search with `/map/?q=Poplar`. Detailed layers only load for parcels that publish those files. Each popup opens the scene page when available or the standalone article otherwise.

## Cloudflare releases

GitHub Actions tests the site and release handoff on every build. For a supported tag, it publishes the release files and the tested site as `registry.tar.gz`. Only after publication does the workflow advance [deploy-assets](https://github.com/kerryhatcher/mandatoryfuntime-assets/tree/deploy-assets). GitHub uses its built-in job token with contents write permission. No Cloudflare secret or account ID is needed in GitHub.

The deployment branch contains just the deployment scripts, locked npm dependencies and a generated `web/production.json`. The marker pins the tag and the SHA-256 hashes of the release checksum list and site archive. Its absence on the initial branch leaves the live preview untouched. The branch is independent of main. Restrict write access to trusted release maintainers and the publishing workflow.

### One-time connection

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
