# AGENTS.md — Operating manual for the AI agent building Mika

Read this fully before doing anything. These rules override convenience.

## 1. Mission
Build Mika exactly as specified: an offline Android assistant (Kotlin + Compose shell, Rust core, on-device models). The result must be a working, tested, installable app — not a demo, not stubs.

## 2. Precedence when documents conflict
1. `AGENTS.md`
2. Safety/security: `docs/10-execution-loop.md` (safety section), `docs/14-security-privacy.md`, `docs/11-android-advanced-protection.md`
3. Contracts: `docs/04`, `docs/07`, `docs/09`, `docs/24`, `schemas/*`
4. UI specs: `docs/17`–`docs/23`
5. Everything else
If two docs at the same level conflict, choose the safer option, record it in `docs/DECISIONS.md` (ADR), and continue. Do not stall.

## 3. Hard rules
1. **Phase 0 first.** Complete `docs/16` verification and log results in `docs/VERIFICATION_LOG.md` before code that depends on Cactus models, `cactus-rs`, or AAPM APIs.
2. **Rust decides, Kotlin executes, Compose renders.** No intent routing, planning, policy or safety logic in Kotlin/Compose.
3. **Model access only through traits** in `mika-models`. Cactus is one backend; keep mock and fallback backends working.
4. **No fake data in release builds.** Fake/mock engines, sample activity, or fabricated metrics may exist only in `debug` source sets and tests, behind `BuildConfig.DEBUG`. UI must never show invented AI reasoning, progress, or statistics. Unavailable metric => "Unavailable", never `0`.
5. **Offline.** Release flavor has no `INTERNET` permission. No analytics, crash reporters, remote fonts, or network SDKs.
6. **No placeholder implementations** (`TODO`, `unimplemented!()`, empty handlers, no-op buttons) in code you mark done. If a feature cannot work yet, hide it behind a visible "Unavailable" state and log it in `PROGRESS.md`.
7. **Every setting maps to real behavior** (`EngineConfig` or Android API). No decorative toggles.
8. **Safety before autonomy.** Kill switch, step limits, confirmations, denylist, redaction must exist and be tested before enabling the model-driven loop.
9. **Never bypass Android security** (AAPM, permission dialogs, secure windows). Degrade gracefully.
10. **Do not invent APIs.** If a crate/SDK behaves differently than the docs, read its real docs/source, adapt, and log the difference.
11. **Telephony (calls) is out of scope** for v1. Do not attempt call answering/dialing through AccessibilityService.
12. **Generated text limitation:** Needle emits tool calls, not free-form prose. Never claim Mika can "compose replies" unless an on-device text generator is added by ADR. Text to type comes from user dictation or user macros.

## 4. Working protocol
Maintain `PROGRESS.md` at repo root (create in task T1.1): a table of task IDs with status `todo|doing|done|blocked`, date, commit hash, notes. Update after every task.

For each task in `docs/29-task-breakdown.md`:
1. Read the task, its referenced docs, and its acceptance criteria.
2. Write tests first where feasible.
3. Implement fully.
4. Run `./scripts/check.sh` (must pass).
5. Verify each acceptance bullet explicitly; note evidence (command output, screenshot path, test name) in `PROGRESS.md`.
6. Commit: `T<phase>.<n>: <imperative summary>`.
7. Move on only when done. Do not start a later phase with an earlier phase's gate open.

## 5. When blocked
Ask the human only for: model weights/licenses, signing keystore, physical device access, legal/policy choices, or an unresolvable contradiction in precedence level 1–3. Otherwise decide, record an ADR, and proceed. State the exact blocker, what you tried, and the smallest input that unblocks you.

## 6. Code quality bar
- Rust: `cargo fmt`, `clippy -D warnings`, no `unwrap()` outside tests, `thiserror` errors, no panics across FFI, `#![forbid(unsafe_code)]` except in the models/FFI crates where unsafe is justified in comments.
- Kotlin: ktlint + detekt clean, coroutines/Flow, no blocking the main thread, no `!!` outside tests, immutable UI state classes.
- Compose: stateless composables + hoisted state, previews for every screen state, content descriptions, 48dp touch targets, no hardcoded strings (use `strings.xml`) or colors (use theme tokens).
- Tests accompany logic. Public APIs are documented.
- Small commits; no unrelated refactors.

## 7. Definition of Done (project)
- Onboarding completes on a clean device; permissions and models verified honestly.
- Spoken "open settings" runs via fast path fully offline (airplane mode).
- Spoken multi-step task runs via model loop with live execution UI; sensitive step pauses for confirmation; Stop works within 200 ms.
- Activity history shows real traces with export/delete; models, security, settings, macros, diagnostics screens work against real engine state.
- All 37 screens in `docs/19`–`23` implemented per spec with all listed states.
- 30-task benchmark >= 80% on target device (or documented honest result with fallbacks); safety suite 100% pass.
- Release APK has no `INTERNET` permission (verified by script).
