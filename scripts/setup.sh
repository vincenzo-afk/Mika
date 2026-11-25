#!/usr/bin/env bash
# Verifies toolchain for Mika. Exits non-zero if anything required is missing.
set -u
fail=0
need() { if command -v "$1" >/dev/null 2>&1; then printf "ok   %s\n" "$1"; else printf "MISSING %s  (%s)\n" "$1" "$2"; fail=1; fi; }
need rustc "install via https://rustup.rs"
need cargo "install via https://rustup.rs"
need java "JDK 17"
need adb "Android platform-tools"
need python3 "Python 3.10+"
command -v cargo-ndk >/dev/null 2>&1 && echo "ok   cargo-ndk" || { echo "MISSING cargo-ndk  (cargo install cargo-ndk)"; fail=1; }
for t in aarch64-linux-android x86_64-linux-android; do
  rustup target list --installed 2>/dev/null | grep -q "$t" && echo "ok   target $t" || { echo "MISSING target $t (rustup target add $t)"; fail=1; }
done
[ -n "${ANDROID_NDK_HOME:-}" ] && echo "ok   ANDROID_NDK_HOME=$ANDROID_NDK_HOME" || { echo "MISSING ANDROID_NDK_HOME"; fail=1; }
[ -n "${ANDROID_HOME:-}${ANDROID_SDK_ROOT:-}" ] && echo "ok   Android SDK" || { echo "MISSING ANDROID_HOME"; fail=1; }
exit $fail
