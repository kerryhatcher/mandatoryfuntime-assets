#!/usr/bin/env bash
# Copy only the deploy tooling. Release binaries stay on GitHub Releases and R2.
set -euo pipefail
out="${1:?deployment branch directory}/web"
mkdir -p "$out"
cp web/{package.json,package-lock.json,package-worker.mjs,release.py,cloudflare.py,cdn_map_bundle.py,r2_upload.py} "$out/"
if [[ $# == 4 ]]; then
  jq -n --arg tag "$2" \
    --arg checksums "$(sha256sum "$3" | cut -d' ' -f1)" \
    --arg registry "$(sha256sum "$4" | cut -d' ' -f1)" \
    '{tag:$tag,checksums:$checksums,registry:$registry}' > "$out/production.json"
fi
