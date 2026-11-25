#!/usr/bin/env bash
# Runs Rust benches and the PC model latency bench; writes bench/results.json.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p bench
cargo bench --workspace
cargo run -p mika-cli --release -- bench --out bench/results.json
echo "Wrote bench/results.json"
