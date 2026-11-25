# 12 — Roadmap (Overview)

Two tracks that merge: **Engine track (E)** and **UI track (U)**. Granular tasks, files and acceptance criteria are in `29-task-breakdown.md`. This page is the shape.

| Phase | Name | Track | Outcome |
|---|---|---|---|
| 0 | Verification gate | both | Reality of Cactus/models/AAPM known; fallbacks chosen; workspace builds |
| 1 | Foundation | both | Workspace, schemas, `mika-actions`, mock models, CI, Android skeleton + theme |
| 2 | Engine on PC | E | Needle/Mirage/Whistle backends (or fallbacks), pruner, state machine, policy, traces, model manager, macros — all tested with `mika-cli` |
| 3 | UI with fake engine | U | S01–S17 (P0) running against `FakeEngineRepository`; navigation shell; design system complete |
| 4 | Bridge & integration | E+U | UniFFI on device; `RealEngineRepository`; mock-model engine drives real UI |
| 5 | Android senses & hands | E+U | AccessibilityService, executor, screenshots, audio, TTS, foreground service |
| 6 | Real models & full loop | E | Whistle/Needle/Mirage on device; confirmations end-to-end; benchmark |
| 7 | Management screens | U | Activity, Models, Security, Settings (S18–S31) wired to real engine |
| 8 | Macros, diagnostics, polish | U+E | S32–S37, metrics, troubleshooting |
| 9 | Hardening | both | AAPM, safety suite, perf budgets, soak, accessibility audit |
| 10 | Release | both | Signed offline APK, manifest-based model install, docs |

## UI priority map (from product spec)
P0: S01–S17 · P1: S18–S31 (Activity, Models, Security, Settings) · P2: S32–S37 (Macros, Diagnostics, Performance, Troubleshooting, About).

## Gates
- No model loop before safety (Phase 2 policy + Phase 6 kill switch/confirm tests).
- No release before `verify_offline.sh`, safety suite 100%, all screens × states implemented.
