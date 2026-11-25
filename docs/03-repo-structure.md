# 03 — Repository Structure

```
mika/
├─ PROGRESS.md                     # agent-maintained
├─ AGENTS.md  README.md  CHANGELOG.md
├─ docs/                           # this plan (+ DECISIONS.md, VERIFICATION_LOG.md)
├─ schemas/                        # JSON Schemas & examples (source of truth for contracts)
├─ scripts/                        # setup.sh check.sh build_android.sh fetch_models.sh bench.sh verify_offline.sh
├─ Cargo.toml                      # workspace
├─ rust/
│  ├─ mika-actions/                # Action, ToolCall, ActionResult, JSON-Schema export
│  ├─ mika-pruner/                 # RawUiTree → PrunedScreen
│  ├─ mika-models/                 # traits + cactus/ mock/ ort/ fallback/ backends, ModelManager
│  ├─ mika-core/
│  │   └─ src/{engine.rs,state.rs,config.rs,events.rs,router/,policy/,trace/,macros/,metrics.rs,error.rs}
│  ├─ mika-ffi/                    # UniFFI cdylib + uniffi-bindgen bin
│  └─ mika-cli/                    # PC harness: plan, see, listen, replay, bench
├─ android/
│  ├─ settings.gradle.kts  build.gradle.kts  gradle/libs.versions.toml
│  └─ app/
│     ├─ src/main/{AndroidManifest.xml,res/(font,values,xml,drawable)}
│     ├─ src/main/java/ai/mika/
│     │  ├─ MikaApp.kt  MikaActivity.kt
│     │  ├─ di/                    # Hilt modules
│     │  ├─ engine/                # EngineHost, EngineRepository, RealEngineRepository, mappers, bridge/ (generated)
│     │  ├─ service/               # MikaForegroundService, NotificationFactory
│     │  ├─ a11y/                  # MikaAccessibilityService, TreeSnapshotter, ActionExecutor
│     │  ├─ audio/                 # AudioCapture, EarconPlayer
│     │  ├─ vision/                # ScreenshotProvider
│     │  ├─ tts/                   # Speaker
│     │  ├─ device/                # AdvancedProtection, PermissionChecker, BatteryOptimization, AppCatalog
│     │  ├─ data/                  # SettingsStore (DataStore), ConversationDb (Room), MacroFiles
│     │  └─ ui/
│     │     ├─ theme/              # Color.kt Type.kt Shape.kt Theme.kt Tokens.kt
│     │     ├─ components/         # MikaOrb, StatusChip, MikaCard, PermissionCard, ModelCard, StepList, ...
│     │     ├─ nav/                # Routes.kt, MikaNavHost.kt, BottomBar.kt
│     │     └─ screens/{onboarding,home,assistant,execution,confirmation,activity,models,security,settings,macros,diagnostics,about}/
│     ├─ src/debug/java/ai/mika/   # FakeEngineRepository, DebugMenu (debug only)
│     ├─ src/test/  src/androidTest/
│     └─ src/main/jniLibs/arm64-v8a/   # gitignored build output
├─ models/                         # gitignored; manifest.json committed as models/manifest.example.json
├─ fixtures/{screens,trees,traces,audio}/
└─ bench/
```

## Dependency rules
- `mika-actions` → none. `mika-pruner` → actions. `mika-models` → actions. `mika-core` → actions, pruner, models. `mika-ffi` → core only.
- Kotlin `ui/**` depends on `engine/EngineRepository` **interface** only (never on generated bindings directly).
- `engine/bridge/**` is generated; never hand-edit.
- `src/debug/**` must not be referenced from `src/main/**` (use Hilt module in debug source set to provide Fake).

## Naming
Package `ai.mika`; application id `ai.mika.assistant`; Rust crates `mika-*`; screens `XxxScreen`, ViewModels `XxxViewModel`, UI state `XxxUiState`, events `XxxEvent`; routes in `Routes.kt`.
