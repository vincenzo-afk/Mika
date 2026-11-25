# PROGRESS

| Task | Status (todo/doing/done/blocked) | Date | Commit | Evidence / notes |
|---|---|---|---|---|
| T0.1 | done | 2026-11-25 | 76bdb0b | Verified `cactus-rs` v0.3.0 & `cactus-sys` v0.3.0 on crates.io (MIT OR Apache-2.0); `Cactus-Compute/{whistle,needle3,mirage}` on Hugging Face. Logged in `docs/VERIFICATION_LOG.md`. |
| T0.2 | blocked | 2026-11-25 | 76bdb0b | Model weights not yet downloaded/run on PC; requires downloading weights from Hugging Face (`Cactus-Compute/*`). |
| T0.3 | blocked | 2026-11-25 | 76bdb0b | Depends on T0.2 model weights. |
| T0.4 | blocked | 2026-11-25 | 76bdb0b | Android SDK/NDK, `cargo-ndk`, `adb`, and physical arm64 phone not present on this PC. |
| T0.5 | done | 2026-11-25 | 76bdb0b | Verified `AdvancedProtectionManager` (`isAdvancedProtectionEnabled`, `registerCallback`, `QUERY_ADVANCED_PROTECTION_MODE`) and Android 14/15/16 FGS `microphone` rules. Logged in `docs/VERIFICATION_LOG.md`. |
| T0.6 | done | 2026-11-25 | 76bdb0b | Recorded ADR-0001 (pinned versions), ADR-0002 (trait + mock/fallback path while weights/device pending), ADR-0003 (default wake phrase "hey mika") in `docs/DECISIONS.md`. |
| T1.1 | done | 2026-11-25 | 76bdb0b | Workspace `Cargo.toml`, 6 Rust crates, `.gitignore`, `.github/workflows/ci.yml`. `cargo check` & `clippy` pass. (Android Gradle sync pending Android SDK on host). |
| T1.2 | done | 2026-11-25 | 76bdb0b | `scripts/validate_schemas.py` verified passing on all schemas and examples. |
| T1.3 | done | 2026-11-25 | 76bdb0b | `rust/mika-actions/src/lib.rs`: 20 `Action` variants, `ToolCall`, `LoweredAction`, `ActionResult`, `step_title`, `validate_args`, schema sync test; 35/35 tests pass. |
| T1.4 | done | 2026-11-25 | 76bdb0b | `rust/mika-models/src/{traits.rs,types.rs,mock.rs}`: traits, `ModelStatus`, deterministic `Mock*` backends; 3/3 tests pass. |
| T1.5 | done | 2026-11-25 | 76bdb0b | `rust/mika-core/src/{error.rs,state.rs,config.rs,events.rs}`: 31 `ErrorCode`s, `EngineSnapshot`, `EngineState`, `EngineConfig`; 3/3 tests pass. |
| T1.6 | doing | 2026-11-25 | | Scaffolded `android/` Gradle files, offline/withDownloader manifests, `accessibility_service_config.xml`, `strings.xml`, `Color.kt`, `Theme.kt`, `Routes.kt` (all 37 routes), `MikaApp`, `MikaActivity`, `ThemeContrastTest`. Gradle sync/test blocked on Android SDK install. |
| T1.7 | doing | 2026-11-25 | | Implemented `EngineModels.kt`, `EngineRepository.kt`, and debug-only `FakeEngineRepository.kt` with all 7 scenarios. Gradle test pending Android SDK. |
| T2.1 | done | 2026-11-25 | 76bdb0b | `rust/mika-pruner/src/lib.rs`: `RawUiTree` -> `PrunedScreen` with password redaction, text merging, deduplication, 120-node cap; 5/5 tests pass. |
| T2.2 | done | 2026-11-25 | 0883eda | `rust/mika-core/src/router/{normalize.rs,fast.rs}`: normalization, spoken numbers, fast-path table (>=5 phrasings/rule), macro/model routing; 14/14 router tests pass. |
| T2.3 | done | 2026-11-25 | 0883eda | `rust/mika-core/src/policy/{denylist.rs,categories.rs,redact.rs,validate.rs}`: denylist, locked categories, password rule, OTP redaction, adversarial prompt-injection tests; 7/7 policy tests pass. |
| T2.4 | done | 2026-11-25 | 0883eda | `rust/mika-core/src/trace/store.rs`: JSONL trace writer, `list_tasks`, `get_trace`, `export_trace`, `delete_trace`, `purge_traces` (1000-task purge test passes). |
| T2.5 | done | 2026-11-25 | 0883eda | `rust/mika-core/src/orchestrator.rs`: pure `Orchestrator::step`, all transitions, confirmation, loop detection, retries, cancel from every active state < 200 ms; 5/5 orchestrator tests pass. |
| T2.6 | done | 2026-11-25 | 853d9c5 | `ask_user` + dictation flow in `Orchestrator`: speaks question, captures dictated transcript, feeds `PolicyContext::user_dictated_and_confirmed` + confirmation sheet; `ask_user_dictation_flow_and_confirmation` test passes. |
| T2.7 | done | 2026-11-25 | 853d9c5 | `rust/mika-core/src/macros/engine.rs`: `validate_macro`, `MacroDef`, `OnFailure`, collision/node-id/denylist/max-20 checks; validates `schemas/macro.example.json`. |
| T2.8 | done | 2026-11-25 | 853d9c5 | `rust/mika-models/src/manager.rs`: `ModelManager` with real SHA-256 verification, atomic staging/install, tamper detection (`ChecksumMismatch`), cleanup; `import_verifies_sha256_and_rejects_tamper` passes. |
| T2.9 | done | 2026-11-25 | 853d9c5 | `rust/mika-core/src/metrics.rs`: `LatencyHistogram` (p50/p95, `None` when empty) and `MetricsSnapshot`; 2/2 metrics tests pass. |
| T2.10 | blocked | 2026-11-25 | | Depends on T0.2 model weights for live Cactus inference (`cactus-rs` v0.3.0 ready behind traits). |
| T2.11 | done | 2026-11-25 | 853d9c5 | `rust/mika-cli/src/main.rs`: `route`, `prune`, `validate-macro`, `run` (end-to-end mock loop), `version`; 2/2 CLI tests + smoke runs pass. |
| T4.1 | done | 2026-11-25 | | `rust/mika-core/src/engine.rs` (`MikaEngine` + `HostCallbacks`) and `rust/mika-ffi/src/{lib.rs,uniffi-bindgen.rs}` (`uniffi 0.32.2`, `catch_unwind`, `ffi_version() == 1`); `cargo clippy` + `uniffi-bindgen` build pass. |
