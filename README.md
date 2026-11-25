# Mika — Complete Build Plan v2 (Agent-Readable)

**Mika** — *your private, on-device AI assistant.* A fully offline, voice-controlled Android assistant that listens, understands the screen, decides, and operates other apps for you, with a premium Compose UI, a Rust cognitive core, and on-device models (Cactus engine: Whistle, Mirage, Needle, optional Laya).

> **AI agent: start with `AGENTS.md`. Then read this index, then follow `docs/29-task-breakdown.md` task by task.** Do not skip Phase 0.

## What is in this package
| Area | Files |
|---|---|
| Rules & process | `AGENTS.md`, `docs/30-conventions-and-adrs.md`, `templates/` |
| Product & architecture | `docs/00-overview.md`, `docs/01-architecture.md`, `docs/03-repo-structure.md` |
| Rust core & models | `docs/04-rust-core.md`, `docs/05-model-layer.md`, `docs/06-ui-pruner-spec.md`, `docs/07-tool-schema.md`, `docs/10-execution-loop.md` |
| Android & bridge | `docs/08-android-shell.md`, `docs/09-uniffi-bridge.md`, `docs/11-android-advanced-protection.md` |
| UI / UX (37 screens) | `docs/17-ui-design-system.md`, `docs/18-ui-architecture-and-navigation.md`, `docs/19`–`docs/23` screen specs |
| Data & contracts | `docs/24-data-and-persistence.md`, `docs/25-macros-spec.md`, `docs/26-diagnostics-and-metrics.md`, `docs/27-error-catalog.md`, `schemas/` |
| Reference code | `docs/28-code-skeletons.md` (Rust + Kotlin + Gradle + manifest) |
| Execution plan | `docs/12-roadmap.md` (overview), `docs/29-task-breakdown.md` (granular tasks) |
| Quality, safety, release | `docs/13-testing.md`, `docs/14-security-privacy.md`, `docs/15-build-release.md`, `docs/16-risks-open-questions.md` |
| Tooling | `scripts/` (setup, check, build_android, fetch_models, bench) |

## Reading order for a builder agent
1. `AGENTS.md` → 2. `00` → 3. `01` → 4. `16` (verification gate) → 5. `03` → 6. `04`,`05`,`07`,`09` (contracts) → 7. `10`,`14` (safety) → 8. `17`,`18` then the screen docs → 9. `24`–`28` → 10. `29` (do the work).

## Product summary
- Kotlin shell: UI (Jetpack Compose), foreground service, AccessibilityService, audio, screenshots, TTS.
- Rust core: orchestrator state machine, UI pruner, intent router (fast path), safety policy, trace logger, model manager, macro validator.
- Models: Whistle (wake word + STT), Mirage (vision), Needle 3 (tool calls), Laya (optional judge).
- UI renders engine state and forwards user intent. **Rust decides; Compose displays.**

## Status of external claims
Cactus, its models, `cactus-rs`, Sol-Next numbers, and Android 17 AAPM behavior come from a source blueprint and are **unverified**. `docs/16` defines the Phase 0 gate; `docs/05` defines fallbacks so the project can still be completed if something is unavailable.
