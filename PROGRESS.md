# PROGRESS

| Task | Status (todo/doing/done/blocked) | Date | Commit | Evidence / notes |
|---|---|---|---|---|
| T0.1 | done | 2026-11-25 | | Verified `cactus-rs` v0.3.0 & `cactus-sys` v0.3.0 on crates.io (MIT OR Apache-2.0); `Cactus-Compute/{whistle,needle3,mirage}` on Hugging Face. Logged in `docs/VERIFICATION_LOG.md`. |
| T0.2 | blocked | 2026-11-25 | | Model weights not yet downloaded/run on PC; requires downloading weights from Hugging Face (`Cactus-Compute/*`). |
| T0.3 | blocked | 2026-11-25 | | Depends on T0.2 model weights. |
| T0.4 | blocked | 2026-11-25 | | Android SDK/NDK, `cargo-ndk`, `adb`, and physical arm64 phone not present on this PC. |
| T0.5 | done | 2026-11-25 | | Verified `AdvancedProtectionManager` (`isAdvancedProtectionEnabled`, `registerCallback`, `QUERY_ADVANCED_PROTECTION_MODE`) and Android 14/15/16 FGS `microphone` rules. Logged in `docs/VERIFICATION_LOG.md`. |
| T0.6 | done | 2026-11-25 | | Recorded ADR-0001 (pinned versions), ADR-0002 (trait + mock/fallback path while weights/device pending), ADR-0003 (default wake phrase "hey mika") in `docs/DECISIONS.md`. |
| T1.1 | done | 2026-11-25 | | Workspace `Cargo.toml`, 6 Rust crates (`mika-actions`, `mika-pruner`, `mika-models`, `mika-core`, `mika-ffi`, `mika-cli`), `.gitignore`, `.github/workflows/ci.yml`. `cargo check --workspace` & `cargo clippy --workspace --all-targets -- -D warnings` pass. (Android Gradle sync pending Android SDK on host). |
| T1.2 | done | 2026-11-25 | | `scripts/validate_schemas.py` verified passing on all schemas and examples. |
| T1.3 | done | 2026-11-25 | | `rust/mika-actions/src/lib.rs`: all 20 `Action` variants, `ToolCall`, `LoweredAction`, `ActionResult`, `step_title`, `validate_args`, `schemars` schema sync test; 35/35 tests pass. |
| T1.4 | done | 2026-11-25 | | `rust/mika-models/src/{traits.rs,types.rs,mock.rs}`: `SpeechModel`, `VisionModel`, `ToolModel`, `JudgeModel`, `ModelBackend`, `ModelStatus`, and deterministic `Mock*` backends; 3/3 tests pass. |
| T1.5 | done | 2026-11-25 | | `rust/mika-core/src/{error.rs,state.rs,config.rs,events.rs}`: all 31 `ErrorCode`s with catalog entries, `EngineSnapshot`, `EngineState`, `EngineConfig` matching `schemas/engine-config.schema.json` defaults; 3/3 tests pass. |
| T1.6 | blocked | 2026-11-25 | | Android SDK/JDK Gradle toolchain not installed on host; ready to scaffold once Android SDK is available. |
| T1.7 | blocked | 2026-11-25 | | Depends on T1.6 Android project skeleton. |
| T2.1 | done | 2026-11-25 | | `rust/mika-pruner/src/lib.rs`: `RawUiTree` -> `PrunedScreen` with visibility/bounds filtering, password redaction, text merging, deduplication, 120-node cap, reading-order IDs, `screen_hash`, `to_prompt_text()`; 5/5 tests pass. |
| T2.2 | todo | | | Next: Normalizer + fast-path router (`docs/10` §3). |
