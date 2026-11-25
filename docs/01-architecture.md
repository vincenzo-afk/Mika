# 01 — Architecture

## Layers
```
┌──────────────────────────────────────────────────────────┐
│ L0  Presentation (Kotlin, Jetpack Compose)  — docs 17-23 │
│     Screens · ViewModels · Navigation · Theme            │
├──────────────────────────────────────────────────────────┤
│ L1  Android Integration (Kotlin)            — doc 08     │
│     ForegroundService(EngineHost) · AccessibilityService │
│     AudioCapture · ScreenshotProvider · Speaker · Stores │
├───────────────────────  UniFFI  ─────────────────────────┤
│ L2  Cognitive Core (Rust cdylib)            — docs 04-07 │
│     Orchestrator · Router · Pruner · Policy · Traces     │
│     ModelManager · MacroEngine · Metrics                 │
├──────────────────────────────────────────────────────────┤
│ L3  Models (Cactus in-process; ORT for Laya) — doc 05    │
│     Whistle · Mirage · Needle 3 · Laya                   │
└──────────────────────────────────────────────────────────┘
```

## Golden rules
- Compose **renders state and forwards user actions**. It never decides what to do.
- Rust is the only source of truth for engine state, policy, traces, model status.
- Kotlin implements OS-facing callbacks (observe, act, speak) and stores UI preferences.
- One process. The engine lives in `EngineHost` owned by the foreground service; the Activity binds to it. The UI can be destroyed while the engine keeps working.

## Components
| Component | Layer | Responsibility |
|---|---|---|
| `MikaActivity` + Compose nav | L0 | Single-activity UI |
| ViewModels | L0 | Map `EngineSnapshot`/stores → `UiState`; send `UiEvent`s to repositories |
| `EngineRepository` | L0/L1 | Interface the UI uses; real impl wraps UniFFI `MikaEngine`; debug impl = `FakeEngine` |
| `EngineHost` | L1 | Creates/owns `MikaEngine`, bridges callbacks, exposes `StateFlow<EngineSnapshot>` and `SharedFlow<EngineEvent>` |
| `MikaForegroundService` | L1 | Keeps process alive, mic capture, persistent notification with Stop |
| `MikaAccessibilityService` | L1 | Tree snapshots, actions, screenshots |
| `SettingsStore` (DataStore) | L1 | UI + engine preferences → `EngineConfig` |
| `Orchestrator` | L2 | State machine, loop control |
| `Policy` | L2 | Validation, confirmations, denylist, redaction |
| `TraceStore` | L2 | JSONL traces, summaries, retention, export |
| `ModelManager` | L2 | Manifest, import, checksum, load/unload, status |
| `MacroEngine` | L2 | Validate/run macros through the same policy |
| `Metrics` | L2 | Latency histograms, counters |

## End-to-end sequence (voice command)
1. `AudioCapture` → `push_audio` → Whistle → wake → `Listening`.
2. Final transcript → `Understanding` (normalize, route).
3. Fast path match? → `Executing` directly. Else `Planning`.
4. `Observing`: `Observer.capture_ui()` → prune; optional screenshot → Mirage.
5. Needle → `ToolCall`; optional Laya.
6. `Policy.validate` → maybe `AwaitingConfirmation` (Speaker prompt + UI sheet S16).
7. `Actuator.perform(Action)`.
8. `Verifying` → loop or `Completed|Failed|Cancelled`.
9. `TraceStore` finalizes the task; UI updates Activity.

## Threads
- Audio thread (Kotlin) → lock-free ring buffer → Rust (`push_audio` non-blocking).
- Orchestrator thread (Rust, single owner of state).
- Inference pool (Rust): model calls with timeouts.
- UI main thread: never blocked; engine calls from UI go through `Dispatchers.Default`/IO in repository.
- Engine → UI: events delivered via UniFFI callback on engine thread; `EngineHost` converts to Flow (conflated state, buffered events).

## Process / lifecycle
- Service start (user enables Mika or boot, if user opted in) → init engine → `Ready`.
- Activity create/destroy does not affect engine.
- Process death → service restarts (STICKY) → engine re-init → UI shows "Engine restarted" banner and active task is marked `Failed(reason=ProcessDied)` in trace.
- Engine crash/panic → caught at FFI boundary → `EngineStatus::Error(code)` → S11 shows recovery card (retry/diagnostics).

## Cross-cutting concerns
- **Honesty**: UI state reflects actual engine state; metrics only if measured.
- **Privacy**: redaction in Rust before data reaches models, traces, or UI.
- **Observability**: every transition and decision traced (summarized, redacted).
- **Extensibility**: new tool = enum variant + schema + executor + policy classification + test (checklist in `docs/07`).
