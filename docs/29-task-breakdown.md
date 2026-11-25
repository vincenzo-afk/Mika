# 29 — Task Breakdown (the build order)

Format: **ID — title** · *Deps* · *Output* · **Accept**. Update `PROGRESS.md` after each. Do not start a phase until the previous phase's gate tasks (marked ⛔) pass. Engine = E, UI = U.

## Phase 0 — Verification (both)
- **T0.1 Verify Cactus & cactus-rs** · Output: notes in `docs/VERIFICATION_LOG.md` · **Accept** official source/licence/version found or marked missing; ADR for fallback.
- **T0.2 Obtain & run each model on PC** (Whistle, Needle, Mirage, Laya) · **Accept** I/O formats recorded; real SHA-256 computed; `models/manifest.json` created.
- **T0.3 Needle accuracy probe** (20 hand-written goal+pruned-screen pairs) · **Accept** valid-JSON rate and correctness recorded; fallback decision if < 70%.
- **T0.4 Android feasibility** (hello-world APK: UniFFI + JNA + Rust `ffi_version()`; Cactus .so loads; Vulkan/CPU) · **Accept** runs on a real arm64 phone.
- **T0.5 Verify AAPM/Accessibility policy docs & foreground-service rules** · **Accept** API names + behavior logged.
- **T0.6 Decisions** · **Accept** ADRs for fallbacks, wake phrase, versions pinned. ⛔

## Phase 1 — Foundation
- **T1.1 Repo skeleton** · Output: workspace, folder tree (`03`), `PROGRESS.md`, `.gitignore`, CI stub · **Accept** `cargo check` + Gradle sync pass.
- **T1.2 Scripts** · finish `scripts/*` from this package · **Accept** `check.sh` runs on clean checkout.
- **T1.3 `mika-actions`** (E) · types, serde, `schemars` schema, schema-sync test vs `schemas/tool-call.schema.json`, 30+ serde tests · **Accept** all functions in `07` round-trip; unknown function rejected.
- **T1.4 `mika-models` traits + mock backend** (E) · **Accept** scripted fixtures drive plan/see/speech traits.
- **T1.5 Core types** (E) · `state.rs`, `config.rs`, `events.rs`, `error.rs` with all codes from `27` + schema for config defaults · **Accept** config default JSON equals `schemas/engine-config.schema.json` defaults; every ErrorCode has catalog entry (test).
- **T1.6 Android project skeleton** (U) · Hilt, Compose, flavors, manifest (no INTERNET offline), `ui/theme` tokens, fonts, icons, `MikaScaffold`, nav shell with all 37 routes as stub placeholders marked visibly “Not implemented” (debug only) · **Accept** app launches; contrast unit test passes; offline manifest verified.
- **T1.7 UI model layer** (U) · `*Ui` models, `EngineRepository` interface, `FakeEngineRepository` (debug) with scenarios in `28` · **Accept** each scenario emits its sequence in tests.

## Phase 2 — Engine on PC (E)
- **T2.1 Pruner** · per `06`; fixtures; proptest; criterion · **Accept** median < 500 µs; password never leaks; ids unique.
- **T2.2 Normalizer + fast-path router** · table in `10` §3 · **Accept** ≥ 5 phrasings per rule; unknown → model route.
- **T2.3 Policy** · validation pipeline (`07`), categories, denylist defaults, redaction, locks · **Accept** safety unit suite (send/pay/delete/password/denylist/adversarial text) 100%.
- **T2.4 TraceStore** · writer, meta, list/query, export, delete, purge, retention caps · **Accept** schema-valid JSONL; 1000-task purge test.
- **T2.5 Orchestrator state machine** · pure `step`; all transitions in `04`; limits, loop detection, retries, cancel · **Accept** replay of 10 recorded mock traces passes; cancel from every active state < 200 ms in test harness.
- **T2.6 Dictation flow + ask_user** · `10` §4 · **Accept** mock run: command lacking text → asks → confirms exact text.
- **T2.7 MacroEngine** · validate/run, collisions, limits · **Accept** schema tests; sensitive step confirms in macro.
- **T2.8 ModelManager** · import/verify/load/remove, statuses, manifest · **Accept** tamper test → `ChecksumMismatch`; atomic install; no partial files after kill (test).
- **T2.9 Metrics & diagnostics** · per `26` · **Accept** unavailable metrics are `None`.
- **T2.10 Cactus backends** · Needle, Mirage, Whistle (or fallbacks) behind traits · **Accept** `mika-cli plan/see/listen` produce valid outputs on fixtures; two Cactus models coexist.
- **T2.11 `mika-cli`** · plan, see, listen, run (end-to-end with mock Observer/Actuator), replay, bench · **Accept** wav→text→ToolCall→mock action run works.
- ⛔ **T2.12 Engine gate** · `check.sh` green; benchmarks recorded.

## Phase 3 — UI with fake engine (U) — can run parallel to Phase 2
- **T3.1 Component library** (`17` §4) with previews/screenshot tests (light/dark/font 1.3).
- **T3.2 Onboarding S01–S10** (`19`) with `PermissionStatusRepository` (real Android checks), `OnboardingStore`, SAF import UI against Fake models · **Accept** resume-after-kill works; statuses never fake Granted.
- **T3.3 Home S11** (`20`) all states · **Accept** driven by Fake scenarios; mic one tap.
- **T3.4 Assistant S12 + Listening S13 + Processing S14** · all 13 states · **Accept** screenshot tests per state.
- **T3.5 Execution S15 + Confirmation S16 + Result S17** · step list, Stop, task chip, notification deep links · **Accept** locked behaviors (back=Reject, no outside dismiss, obscured-touch filter).
- ⛔ **T3.6 P0 UI gate** · all S01–S17 states covered by tests; TalkBack smoke.

## Phase 4 — Bridge & integration
- **T4.1 `mika-ffi`** per `09`; catch_unwind; `ffi_version` · **Accept** bindgen output compiles.
- **T4.2 Build pipeline** `build_android.sh` produce `.so` + bindings · **Accept** APK installs and loads lib on device.
- **T4.3 Mappers + `RealEngineRepository` + `EngineHost`** · exhaustive mapper tests · **Accept** Kotlin round-trip of every record/enum.
- **T4.4 Mock-model engine on device** drives real UI (Home/Assistant) via `submitText` · **Accept** 1000 calls no crash; callbacks cross threads safely.

## Phase 5 — Android senses & hands
- **T5.1 AccessibilityService + TreeSnapshotter** · **Accept** dumps of 5 apps pruned in Rust; counts logged; no leaks.
- **T5.2 ActionExecutor** for every action in `07` + `MikaTestApp` instrumented tests · **Accept** each action verified.
- **T5.3 ScreenshotProvider** · **Accept** screenshots reach Rust; secure window → `Secure` error.
- **T5.4 Audio capture + foreground service + notification (Stop/Pause)** · **Accept** service survives backgrounding; Stop < 200 ms.
- **T5.5 Speaker (TTS) + earcon** · **Accept** missing voice detected and surfaced.
- **T5.6 DeviceInfo, AppCatalog, AdvancedProtection helper** · **Accept** real values; null for unknown.
- **T5.7 Permission flows S05–S08 finalized** against real OS.

## Phase 6 — Real models & full loop
- **T6.1 Whistle on device** wake + STT offline · **Accept** airplane-mode “open settings”; false-wake rate measured.
- **T6.2 Needle on device** + Mirage conditional · **Accept** latency per stage recorded vs budgets.
- **T6.3 Verification + retries + loop detection live** · **Accept** loop test app triggers `LoopDetected`.
- **T6.4 Confirmation end-to-end** (voice+UI+notification) · **Accept** safety suite via device.
- **T6.5 Laya (optional)** · **Accept** feature flag; ambiguous-candidate test.
- ⛔ **T6.6 Benchmark** 30 tasks; report in `bench/results.json`.

## Phase 7 — Management screens (U, real engine)
- **T7.1 Activity S18–S19** · **T7.2 Models S20–S22** · **T7.3 Security S23–S26** · **T7.4 Settings S27–S31 + `SettingsStore.toEngineConfig`** · **Accept (each)** matches `21`/`22` acceptance; settings change engine behavior (test per setting); locked categories inert.

## Phase 8 — Macros, diagnostics, polish
- **T8.1 Macros S34–S35** (`25`) · **T8.2 Diagnostics S32, Performance S33** (`26`) · **T8.3 Troubleshooting S37, About S36 (generated licenses)** · **T8.4 Banners & recovery** (engine restarted, mode degraded) · **Accept** per `23`.

## Phase 9 — Hardening
- **T9.1 AAPM modes end-to-end** (`11`) · **T9.2 Safety suite 100%** (`13`) · **T9.3 Perf tuning** to budgets, cold start ≤ 2.5 s · **T9.4 Soak 30 min** (memory/thermal/battery) · **T9.5 Accessibility audit** (TalkBack, font 1.5, reduced motion) · **T9.6 Offline verification** `verify_offline.sh` + airplane-mode run.

## Phase 10 — Release
- **T10.1 Signed release APK** (human keystore) · **T10.2 Model import docs & manifest finalized** · **T10.3 Fresh-install walkthrough** on clean device · **T10.4 Docs: user README, privacy statement, CHANGELOG, licenses** · **Accept** Definition of Done in `AGENTS.md` §7.
