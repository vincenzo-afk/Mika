#!/usr/bin/env bash
# Builds libmika_ffi.so, generates Kotlin bindings, assembles the APK.
set -euo pipefail
cd "$(dirname "$0")/.."
VARIANT="${1:-OfflineDebug}"     # e.g. OfflineDebug, OfflineRelease
PROFILE=release
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build --$PROFILE -p mika-ffi
cargo run -p mika-ffi --bin uniffi-bindgen generate \
  --library target/aarch64-linux-android/$PROFILE/libmika_ffi.so \
  --language kotlin --out-dir android/app/src/main/java/ai/mika/engine/bridge
(cd android && ./gradlew --no-daemon "assemble${VARIANT}")
echo "Built variant: $VARIANT"
