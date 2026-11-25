#!/usr/bin/env bash
# Full local quality gate. Must pass before any task is marked done.
set -euo pipefail
cd "$(dirname "$0")/.."
echo "== schemas =="; python3 scripts/validate_schemas.py
if [ -f Cargo.toml ]; then
  echo "== rust =="; cargo fmt --all -- --check
  cargo clippy --workspace --all-targets -- -D warnings
  cargo test --workspace
fi
if [ -d android ] && [ -f android/gradlew ]; then
  echo "== android =="; (cd android && ./gradlew --no-daemon ktlintCheck detekt testOfflineDebugUnitTest)
fi
echo "ALL CHECKS PASSED"
