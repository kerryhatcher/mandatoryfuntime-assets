ci:
    cargo fmt --all --check
    cargo clippy --workspace --locked --all-features --all-targets -- -D warnings
    cargo test --workspace --locked
    cargo test --workspace --locked --all-features
    RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features

release tag:
    cargo package --locked -p mft-assets --allow-dirty
    cargo package --locked -p mft-movement --allow-dirty
    cargo build --locked -p mft-preview
    cargo build --locked --example fetch
    uv run --project tools --locked python tools/release.py "{{tag}}"
    cd dist && sha256sum -c SHA256SUMS
    target/debug/mft-preview --check --parcel Q073-0648 --dir dist
    target/debug/mft-preview --check dist/scene.glb --node bridge-01
    target/debug/mft-preview --check dist/bridge-01.glb dist/terrain.glb
    uv run --project tools --locked python tools/smoke.py

export:
    uv run --project tools --locked python tools/export.py

[positional-arguments]
preview *args:
    cargo run --locked -p mft-preview -- "$@"
