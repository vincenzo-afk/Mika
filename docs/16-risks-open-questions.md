# 16 — Risks, Assumptions & Phase 0 Verification Gate

## Unverified assumptions (from source blueprint — treat as claims)
1. Cactus engine, `cactus-rs`, and models Whistle, Mirage, Needle 3, Laya exist as described with Android Vulkan support, and weights are obtainable with acceptable licenses.
2. Sol-Next reference numbers (Rust JNI pruner 17–45 µs, 74–97% token reduction) — aspirational.
3. Android 17 AAPM restricts AccessibilityService as described; `ACTION_CLICK` p99 ≈ 50 ms.
4. Laya runs via ONNX Runtime.
5. Needle can do reliable tool calling over a pruned UI description of arbitrary apps (accuracy unknown).

## Phase 0 checklist — record every outcome in `docs/VERIFICATION_LOG.md` (template in `templates/`)
- [ ] Find official source/docs/licenses/versions for each model and crate.
- [ ] Obtain weights; run each on a PC with a trivial example; record I/O formats.
- [ ] Update `05`/`07` if formats differ; compute real SHA-256 and fill `models/manifest.json`.
- [ ] Build Cactus for `aarch64-linux-android`; confirm Vulkan/CPU and memory on a real phone.
- [ ] Confirm AAPM API names and accessibility policy in official Android docs.
- [ ] Confirm UniFFI version + JNA loading works in a hello-world APK.
- [ ] Decide fallbacks per `05` §6; write ADRs.
- [ ] Measure Needle tool-call accuracy on 20 hand-written (goal, pruned screen) pairs; if < 70% valid, plan fallback or constrained decoding.

## Risks
| Risk | Impact | Mitigation |
|---|---|---|
| Small models misplan on complex UIs | failures | tree primary, vision secondary, retries, judge, fast path, macros |
| Always-on mic battery | UX | low-power wake model, VAD gating, measure early (P5/P6) |
| AAPM/policy blocks a11y | feature loss | operating modes, honest UI |
| OEM background killers | service dies | foreground service, exemption guidance (S08/S37), watchdog |
| Gaps in tree (games, Flutter, WebViews) | blind spots | Mirage + `tap_xy` |
| Wrong irreversible action | harm | confirmations, locks, denylist, kill switch |
| Reply composition expectation | user disappointment | dictation flow; UI never claims generation; ADR if LLM added |
| FFI copy overhead | latency | benchmark, ByteBuffer shim |
| Model licensing | distribution limits | manifest licenses; legal check pre-release |
| UI/engine drift | wrong UI | state-driven UI only; contract tests on mappers; `ffi_version` check |
| Foreground-service microphone start rules (Android 14+) | service fails to start | start from visible UI action; handle exception with S37 guidance |
| TTS voice data missing offline | silent responses | detect and surface in S28/S37 |

## Open questions for the human (do not block; choose defaults and log ADR)
Target devices/min RAM (default: arm64, ≥ 6 GB) · wake phrase (default “Hey Mika”, depends on Whistle) · distribution (default sideload/F-Droid) · key apps to prioritize in the benchmark (default: Settings, Chrome, a messaging app, Maps, Clock) · whether to add an on-device text generator for replies (default: no).
