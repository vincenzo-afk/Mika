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
| T1.4 | done | 2026-11-25 | 76bdb0b | `rust/mika-models/src/{traits.rs,types.rs,mock.rs,heuristic_judge.rs}`: traits, `ModelStatus`, `Mock*` & `HeuristicJudgeModel`; 4/4 tests pass. |
| T1.5 | done | 2026-11-25 | 76bdb0b | `rust/mika-core/src/{error.rs,state.rs,config.rs,events.rs}`: 31 `ErrorCode`s, `EngineSnapshot`, `EngineState`, `EngineConfig`; 3/3 tests pass. |
| T1.6 | doing | 2026-11-25 | 3e64f25 | Scaffolded `android/` Gradle files, offline/withDownloader manifests, theme tokens, `Routes.kt` (all 37 routes), `MikaApp`, `MikaActivity`, `ThemeContrastTest`. Gradle sync/test blocked on Android SDK. |
| T1.7 | doing | 2026-11-25 | 3e64f25 | Implemented `EngineModels.kt`, `EngineRepository.kt`, `FakeEngineRepository.kt` (7 scenarios), `FakeEngineRepositoryTest.kt`. Gradle test pending Android SDK. |
| T2.1 | done | 2026-11-25 | 76bdb0b | `rust/mika-pruner/src/lib.rs`: `RawUiTree` -> `PrunedScreen` with password redaction, text merging, deduplication, 120-node cap; 5/5 tests + fixtures pass. |
| T2.2 | done | 2026-11-25 | 0883eda | `rust/mika-core/src/router/{normalize.rs,fast.rs}`: normalization, spoken numbers, fast-path table (>=5 phrasings/rule), macro/model routing; 14/14 router tests pass. |
| T2.3 | done | 2026-11-25 | 0883eda | `rust/mika-core/src/policy/{denylist.rs,categories.rs,redact.rs,validate.rs}`: denylist, locked categories, password rule, OTP redaction, adversarial prompt-injection tests; 7/7 policy tests pass. |
| T2.4 | done | 2026-11-25 | 0883eda | `rust/mika-core/src/trace/store.rs`: JSONL trace writer, `list_tasks`, `get_trace`, `export_trace`, `delete_trace`, `purge_traces` (1000-task purge test passes). |
| T2.5 | done | 2026-11-25 | 0883eda | `rust/mika-core/src/orchestrator.rs`: pure `Orchestrator::step`, all transitions, confirmation, loop detection, retries, cancel from every active state < 200 ms; 5/5 orchestrator tests pass. |
| T2.6 | done | 2026-11-25 | 853d9c5 | `ask_user` + dictation flow in `Orchestrator` + `ask_user_dictation_flow_and_confirmation` test. |
| T2.7 | done | 2026-11-25 | 853d9c5 | `rust/mika-core/src/macros/engine.rs`: `validate_macro`, `MacroDef`, `OnFailure`, collision/node-id/denylist/max-20 checks; validates `schemas/macro.example.json`. |
| T2.8 | done | 2026-11-25 | 853d9c5 | `rust/mika-models/src/manager.rs`: `ModelManager` with real SHA-256 verification, atomic staging/install, tamper detection (`ChecksumMismatch`). |
| T2.9 | done | 2026-11-25 | 853d9c5 | `rust/mika-core/src/metrics.rs`: `LatencyHistogram` (p50/p95, `None` when empty) and `MetricsSnapshot`. |
| T2.10 | doing | 2026-11-25 | 107323f | All 4 model traits (`SpeechModel`, `VisionModel`, `ToolModel`, `JudgeModel`) wired in `MikaEngine` with `all_four_models_cowork_end_to_end_with_confirmation` test passing; live `cactus-rs` weights pending T0.2. |
| T2.11 | done | 2026-11-25 | | `rust/mika-cli/src/main.rs`: `route`, `prune`, `plan`, `replay`, `bench`, `validate-macro`, `run`, `version`; 3/3 CLI tests + fixture smoke runs pass. |
| T3.1-T3.6 | doing | 2026-11-25 | 3cde71c | UI component library + all 37 routes (`S01`-`S37`) implemented in `android/app/src/main/java/ai/mika/ui/`; Gradle/Compose screenshot tests pending Android SDK. |
| T4.1 | done | 2026-11-25 | 3e64f25 | `rust/mika-core/src/engine.rs` + `rust/mika-ffi/src/{lib.rs,uniffi-bindgen.rs}` (`uniffi 0.32.2`, `catch_unwind`, `ffi_version() == 1`). |
| T5.1-T5.6 | doing | 2026-11-25 | 9796cda | `MikaAccessibilityService`, `TreeSnapshotter`, `ActionExecutor`, `ScreenshotProvider`, `AudioCapture`, `MikaForegroundService`, `Speaker`, `AdvancedProtection`, `AppCatalog`, `PermissionStatusRepository`, `AndroidDeviceCollectors`, `BundledModelInstaller` implemented; device verification pending. |
