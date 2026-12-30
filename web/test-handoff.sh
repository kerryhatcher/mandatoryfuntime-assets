#!/usr/bin/env bash
# Exercise the production handoff without a Cloudflare credential or a GitHub release.
set -euo pipefail
tag=$(jq -r .release web/dist/api/v1/catalog.json)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/releases/$tag" "$tmp/branch"
cp -a dist/. "$tmp/releases/$tag/"
tar -czf "$tmp/releases/$tag/registry.tar.gz" -C web/dist .
bash web/handoff.sh "$tmp/branch" "$tag" dist/SHA256SUMS "$tmp/releases/$tag/registry.tar.gz"
ln -s "$PWD/web/node_modules" "$tmp/branch/web/node_modules"
cd "$tmp/branch/web"
python3 - "$tmp/releases" <<'PY'
import json
import sys
from pathlib import Path
from unittest.mock import patch
import cloudflare as cf

repo = Path(sys.argv[1]).as_uri()
pointer = json.loads(cf.POINTER.read_text())
try:
    cf.prepare(dict(pointer, checksums="0"*64), repo)
except ValueError as exc:
    assert "Checksum mismatch" in str(exc)
else:
    raise AssertionError("Invalid release accepted")
cf.prepare(pointer, repo)
with patch.object(cf, "publish") as upload, patch.object(cf.subprocess, "run") as switch:
    sys.argv = ["cloudflare.py", "deploy"]
    cf.main()
    upload.assert_called_once()
    switch.assert_called_once()
    (cf.ROOT / "dist/api/v1/catalog.json").write_text("{}")
    try:
        cf.main()
    except ValueError as exc:
        assert "catalogs differ" in str(exc)
    else:
        raise AssertionError("Mismatched catalog accepted")
    upload.assert_called_once()
    switch.assert_called_once()
    cf.shutil.copyfile(cf.OUT / "catalog.json", cf.ROOT / "dist/api/v1/catalog.json")
PY
node package-worker.mjs
npm run deploy -- --dry-run
