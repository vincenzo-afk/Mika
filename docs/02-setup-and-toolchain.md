# 02 — Setup & Toolchain

## Required tools
| Tool | Version (min) | Notes |
|---|---|---|
| Rust | stable >= 1.80 | `rustup`, edition 2021 |
| Rust Android targets | — | `aarch64-linux-android` (required), `x86_64-linux-android` (emulator) |
| cargo-ndk | latest | builds .so per ABI |
| Android Studio | current stable | SDK + emulator |
| Android SDK | compileSdk 35+, minSdk 30 | minSdk 30 needed for `AccessibilityService.takeScreenshot` |
| Android NDK | r26+ | set `ANDROID_NDK_HOME` |
| Kotlin | 2.x | Compose |
| JDK | 17 | |
| UniFFI | 0.28+ | `uniffi` crate + `uniffi-bindgen` |
| Vulkan SDK/driver | device | for Cactus GPU path (verify) |
| adb | latest | device deploy and logs |
| Python 3 | 3.10+ | helper scripts, benchmarks, schema checks |
| Gradle | wrapper | included in project |
| cargo-about | latest | Rust license report (S36) |

## Setup commands
```bash
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-ndk
export ANDROID_NDK_HOME=$ANDROID_HOME/ndk/<version>
git clone <repo> mika && cd mika
./scripts/setup.sh        # checks toolchain, downloads models into ./models (see 15-build-release.md)
```

## Test hardware
- Primary: a physical arm64 Android phone (>= 6 GB RAM, Vulkan 1.1+). Accessibility + audio behave differently on emulators.
- Secondary: emulator (API 34/35) for UI-tree and unit work.

## Desktop harness
Phases 1–2 run on PC via `mika-cli` (Rust only) — no Android needed. Use CPU backend if Vulkan unavailable.

## Environment variables
```
MIKA_MODELS_DIR=./models
MIKA_LOG=debug
MIKA_BACKEND=cactus   # cactus | mock
```
