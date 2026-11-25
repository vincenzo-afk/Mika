#!/usr/bin/env bash
# Downloads/copies model files listed in models/manifest.json and verifies SHA-256.
# Usage: fetch_models.sh [--from-dir /path/with/files]
set -euo pipefail
cd "$(dirname "$0")/.."
MANIFEST=models/manifest.json
[ -f "$MANIFEST" ] || { echo "Create $MANIFEST first (see schemas/model-manifest.example.json, fill in Phase 0)"; exit 1; }
SRC=""; [ "${1:-}" = "--from-dir" ] && SRC="$2"
python3 - "$MANIFEST" "$SRC" <<'PY'
import json, sys, hashlib, shutil, pathlib, urllib.request
manifest, src = sys.argv[1], sys.argv[2]
for m in json.load(open(manifest))["models"]:
    dest = pathlib.Path("models") / m["file"]
    if not dest.exists():
        if src:
            shutil.copy(pathlib.Path(src) / m["file"], dest)
        elif m["source"].startswith("http"):
            print("downloading", m["id"]); urllib.request.urlretrieve(m["source"], dest)
        else:
            sys.exit(f"{m['id']}: no download URL; use --from-dir (source={m['source']})")
    h = hashlib.sha256(dest.read_bytes()).hexdigest()
    if h != m["sha256"]:
        sys.exit(f"{m['id']}: checksum mismatch (got {h})")
    print("verified", m["id"])
PY
