# 15 — Build, Models & Release

## Scripts (provided in `scripts/`, finish/extend in task T1.2)
`setup.sh` toolchain check · `check.sh` fmt/lint/tests · `build_android.sh` cargo-ndk + bindgen + gradle · `fetch_models.sh` manifest-driven download/verify (local path override for offline) · `bench.sh` · `verify_offline.sh` (release has no INTERNET).

## Models
- `models/manifest.json` (see `schemas/model-manifest.schema.json`, example `schemas/model-manifest.example.json`): `id, file, sha256, bytes, version, license, source`.
- Dev: `adb push models/ /sdcard/Android/data/ai.mika.assistant/files/models/incoming/` then import in S22; or bundle via `debug` assets.
- Release: S22 imports from device storage via SAF; verification identical. Optional `withDownloader` flavor (adds INTERNET only there) downloads once; default `offline` never has INTERNET.
- Licenses recorded in manifest and shown in S36 About → Licenses.

## Gradle
Flavors `offline` (default) and `withDownloader`; build types `debug` (Fake engine allowed, debug menu) and `release` (minify, shrink resources, no debug classes). `BuildConfig.FFI_VERSION` equals Rust `ffi_version()`.

## Signing
Human provides keystore; never generate/commit one silently. `scripts/` read `MIKA_KEYSTORE`, `MIKA_KEY_ALIAS`, env passwords.

## Distribution
GitHub Releases / F-Droid first; Play Store only after policy review (AccessibilityService use).

## Versioning
SemVer; `FFI_VERSION` integer; schema versions in `schemas/*` (`$id` + `version` field); trace format `trace_version`.

## Release checklist
`verify_offline.sh` ✔ · safety suite ✔ · benchmark report ✔ · screenshot tests ✔ · fresh-install walkthrough on clean device ✔ · licenses screen ✔ · privacy statement ✔ · CHANGELOG ✔.
