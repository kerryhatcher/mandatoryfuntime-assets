ci:
    just terrain-check
    just gameplay-check
    uv run --project tools --locked python -m unittest discover -s tools -p test_exterior_solids.py
    uv run --project tools --locked python -m unittest discover -s web
    uv run --project tools --locked python -m unittest discover -s tools/exteriors
    uv run --project tools --locked python -m unittest discover -s tools/roads
    uv run --project tools --locked python -m unittest discover -s tools/railroads
    uv run --project tools --locked python -m unittest discover -s tools/region
    cargo fmt --all --check
    cargo clippy --workspace --locked --all-features --all-targets -- -D warnings
    cargo test --workspace --locked
    cargo test --locked --manifest-path tools/geometry/Cargo.toml
    cargo test --locked --manifest-path tools/exteriors/rust/Cargo.toml
    cargo test --workspace --locked --all-features
    RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features

release tag:
    cargo package --locked -p mft-assets --allow-dirty
    cargo package --locked -p mft-movement --allow-dirty
    cargo build --release --locked -p mft-preview
    cargo build --locked --example fetch
    uv run --project tools --locked python tools/release.py "{{tag}}"
    cd dist && sha256sum -c SHA256SUMS
    target/release/mft-preview --check --parcel Q073-0648 --dir dist
    target/release/mft-preview --check dist/scene.json --node bridge-01
    target/release/mft-preview --check dist/bridge-01.glb dist/terrain.glb
    uv run --project tools --locked python tools/smoke.py
    just parcel-scenes
    just roads --bundle
    target/release/mft-preview --check --parcel poplar

parcel-scenes:
    just exteriors
    uv run --project tools --locked python tools/parcel_scenes.py

export:
    uv run --project tools --locked python tools/export.py
    just exteriors
    just roads
    just observations

# Standalone GIS layers including survey-only places.
observations:
    uv run --project tools --locked python tools/observations.py

# Validate a pinned import or stage a reviewed refresh outside the checkout.
[positional-arguments]
observation-inventory *args:
    uv run --project tools --locked python tools/import_observations.py "$@"

[positional-arguments]
railroads *ids:
    uv run --project tools --locked python tools/railroads/export.py "$@"

[positional-arguments]
roads *ids:
    uv run --project tools --locked python tools/roads/export.py "$@"

[positional-arguments]
exteriors *ids:
    uv run --project tools --locked python tools/exteriors/export.py "$@"

# Check exported building shells in target/game, optionally by parcel ID.
[positional-arguments]
exterior-check *ids:
    uv run --project tools --locked python tools/exteriors/solids.py "$@"

[positional-arguments]
preview *args:
    cargo run --release --locked -p mft-preview -- "$@"

# Build all downloads and the matching site for local use or publication.
build tag=`python3 -c 'import json;print("v"+json.load(open("parcels/us/ga/bibb/Q073-0648/manifest.json"))["version"])'`:
    just release "{{tag}}"
    just registry "{{tag}}"

# Render the staged CDN and site for a new release tag.
registry tag:
    python3 web/manage.py registry --tag "{{tag}}"

# Serve both origins on loopback without Cloudflare credentials.
serve site_port="4391" cdn_port="4392":
    python3 web/manage.py serve --site-port "{{site_port}}" --cdn-port "{{cdn_port}}"

verify:
    python3 web/manage.py verify
    cd web && npm test

deploy:
    python3 web/manage.py deploy

deploy-cdn:
    python3 web/manage.py deploy-cdn

deploy-site:
    python3 web/manage.py deploy-site

verify-live:
    cd web && LIVE_SITE=1 npm test

# Verify lossless regional grids and terrain export invariants without PostGIS.
terrain-check:
    uv run --project tools --locked python tools/migrate_terrain.py
    uv run --project tools --locked python -m unittest discover -s tools -p test_terrain.py

# Refresh only the county outlines from local PostGIS.
terrain-boundaries:
    python3 tools/snapshot_boundaries.py

# Compare staged CDN height values and exported GLB vertices.
terrain-verify:
    OPENBLAS_NUM_THREADS=1 uv run --project tools --locked python tools/verify_terrain.py

# Regional scenery. No IDs selects the four downtown pilot tiles.
[positional-arguments]
region-inventory *args:
    uv run --project tools --locked python tools/region/inventory.py "$@"

[positional-arguments]
region *args:
    uv run --project tools --locked python tools/region/export.py "$@"

[positional-arguments]
buildings *args:
    just region --layer buildings "$@"

[positional-arguments]
landcover *args:
    just region --layer landcover "$@"

[positional-arguments]
region-check *args:
    uv run --project tools --locked python tools/region/verify.py "$@"

# Exercise both public exporters and load the examples through the game client.
gameplay-check:
    uv run --project tools --locked python -m unittest discover -s tools -p test_gameplay.py
    uv run --project tools --locked python tools/gameplay_examples.py
    cargo test --locked -p mft-assets --test gameplay -- --include-ignored
