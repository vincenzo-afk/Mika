# 18 — UI Architecture & Navigation

## 1. Architecture
Single-activity, Jetpack Compose, MVVM with unidirectional data flow, Hilt DI.
```
Composable (stateless) ◀── UiState ◀── ViewModel ◀── EngineRepository / Stores
        └── UiEvent ───────────────────────────────▶ ViewModel ──▶ repository calls
```
- `UiState`: immutable `data class`/sealed interface per screen; includes `loading`, `error`, `content`.
- `UiEvent`: user intents (`MicTapped`, `StopTapped`, `ApproveClicked`…). Composables never call repositories.
- One-shot effects (navigate, toast, open settings intent) via `Channel`/`SharedFlow` collected in the screen with `LaunchedEffect`.
- ViewModels never import generated UniFFI types — only `*Ui` models from `engine/Mappers.kt`.
- Collect with `collectAsStateWithLifecycle()`. Conflate engine snapshots; do not recompose on `seq`-only noise (use `distinctUntilChanged` on UI-relevant fields).
- The **engine state banner** (current task chip + Stop) is hoisted in `MikaScaffold` so it appears on every main screen while a task runs.

## 2. Shared state sources
| Source | Provides |
|---|---|
| `EngineRepository.snapshot` | engine status/mode/state/task/confirmation/mic level |
| `EngineRepository.events` | confirmation requests, task finished, warnings |
| `PermissionStatusRepository` | real permission/accessibility/battery state, re-checked on resume |
| `SettingsStore` | UI prefs + config values |
| `OnboardingStore` | onboarding step & completion |
| `ConversationRepository` | Room chat history (optional feature) |

## 3. Routes (`ui/nav/Routes.kt`)
| ID | Screen | Route | Graph |
|---|---|---|---|
| S01 | Splash | `splash` | root |
| S02 | Welcome | `onboarding/welcome` | onboarding |
| S03 | Privacy intro | `onboarding/privacy` | onboarding |
| S04 | Permission center | `onboarding/permissions` | onboarding |
| S05 | Microphone setup | `onboarding/mic` | onboarding |
| S06 | Accessibility setup | `onboarding/accessibility` | onboarding |
| S07 | Notification setup | `onboarding/notifications` | onboarding |
| S08 | Battery optimization | `onboarding/battery` | onboarding |
| S09 | Model setup | `onboarding/models` | onboarding |
| S10 | Setup completion | `onboarding/complete` | onboarding |
| S11 | Home | `home` | main (tab) |
| S12 | Assistant | `assistant` | main (tab) |
| S13 | Voice listening | `assistant/listening` | overlay on S12 |
| S14 | Processing | `assistant/processing` | state of S12 |
| S15 | Execution | `execution` | modal/full |
| S16 | Confirmation | `confirmation/{requestId}` | modal sheet |
| S17 | Task result | `result/{taskId}` | modal |
| S18 | Activity | `activity` | main (tab) |
| S19 | Activity details | `activity/{taskId}` | activity |
| S20 | Models | `models` | main (tab) |
| S21 | Model details | `models/{modelId}` | models |
| S22 | Model installation | `models/{modelId}/install` | models |
| S23 | Security center | `security` | from Home & Settings |
| S24 | Permission details & Android protection | `security/permissions` | security |
| S25 | App denylist | `security/denylist` | security |
| S26 | Confirmation preferences | `security/confirmations` | security |
| S27 | Settings | `settings` | main (tab) |
| S28 | Voice settings (+Audio) | `settings/voice` | settings |
| S29 | AI settings | `settings/ai` | settings |
| S30 | Automation settings | `settings/automation` | settings |
| S31 | Privacy settings | `settings/privacy` | settings |
| S32 | Logs & diagnostics | `settings/diagnostics` | settings |
| S33 | Performance monitor | `settings/performance` | settings |
| S34 | User macros | `settings/macros` | settings |
| S35 | Macro editor | `settings/macros/{macroId}` (`new` for create) | settings |
| S36 | About Mika | `settings/about` | settings |
| S37 | Troubleshooting | `settings/troubleshooting` (+`?issue=`) | settings |
General/Notifications/Performance settings categories live as sections in S27 and sub-pages as needed (General, Notifications reuse `SettingRow`; see `22`).

## 4. Navigation rules
- Start destination decided in S01 from `OnboardingStore` (incomplete → resume at saved step; complete → S11). Onboarding completes with `popUpTo(onboarding){inclusive}`.
- Bottom bar tabs preserve state (`saveState/restoreState`); reselecting a tab pops to its root.
- **Execution surfaces:** when `EngineState` ∈ {Executing, Verifying, AwaitingConfirmation} and the app is foreground, show the persistent task chip; tapping opens S15. `AwaitingConfirmation` auto-presents S16 (modal, non-dismissible by outside tap; back = Reject).
- Notification tap → deep link: running task → S15; confirmation pending → S16; else S11. Stop action never opens UI.
- On terminal task state → show S17 (if app foreground) once; otherwise only notification text.
- Permission loss while running (a11y disconnected) → S15 shows failure + S24 deep link.
- Back from S10 exits onboarding flow? No: back disabled on S10; system back from S02 exits app.

## 5. UI ↔ Engine contract (binding)
| UI feature | Source of truth | Call |
|---|---|---|
| State label/orb | `snapshot.state/status/mode` | observe |
| Mic button | — | `startListening()` (or stop via `cancel()`) |
| Send typed command | — | `submitText` |
| Stop | — | `cancel()` (< 200 ms) |
| Confirmation sheet | `snapshot.confirmation` + event | `respondConfirmation(id, approved)` |
| Step list | `snapshot.task.steps` | observe |
| Activity list/details | TraceStore | `tasks`, `trace`, `exportTrace`, `deleteTrace` |
| Models | ModelManager | `models`, `importModel`, `verify`, `load`, `remove` |
| Security status | `PolicyView` + permission repo | `app_policy` + checks |
| Settings | `SettingsStore` → `EngineConfig` | `applyConfig` |
| Macros | files + `validate_macro` | `runMacro` |
| Metrics/diagnostics | Rust + Android collectors | `metrics`, `diagnostics` |

## 6. Process-death & restoration
- `rememberSaveable` for ephemeral UI (text field, scroll); onboarding step in DataStore; active task state derives from engine snapshot on rebind.
- Engine restarted → Banner “Mika restarted. The last task was stopped.” + trace marked `Failed(ProcessDied)`.
- Activity recreation never restarts a task.

## 7. Strings & previews
No literal strings in composables. Each screen file contains `@Preview`s for every state (light/dark, font scale 1.3). Previews use `PreviewData` fixtures, which are `debug`-only.
