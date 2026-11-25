# 08 — Android Shell (Kotlin) — Integration Layer

Kotlin here is plumbing: capture, execute, host, persist UI prefs. Zero decision logic.

## 1. Build config
`minSdk 30`, `targetSdk` latest stable, `compileSdk` latest. Kotlin 2.x, Compose BOM latest stable, Hilt, Navigation Compose, DataStore, Room (conversation only), JNA (UniFFI), Coroutines. Flavors: `offline` (default) / `withDownloader` (see `15`). ABI: `arm64-v8a` (+ `x86_64` debug emulator).

## 2. Manifest
Permissions: `RECORD_AUDIO`, `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_MICROPHONE`, `POST_NOTIFICATIONS`, `WAKE_LOCK`, `REQUEST_IGNORE_BATTERY_OPTIMIZATIONS`, optional `RECEIVE_BOOT_COMPLETED` (only if user enables "start on boot"). **No `INTERNET` in `offline` release.** App listing via `<queries>` for launcher intents (prefer over `QUERY_ALL_PACKAGES`).
Components: `MikaActivity` (single), `MikaForegroundService` (`foregroundServiceType="microphone"`), `MikaAccessibilityService` (`BIND_ACCESSIBILITY_SERVICE`, config `res/xml/accessibility_service_config.xml`), no exported components that can trigger actions.

## 3. EngineHost (process singleton)
Created in `MikaForegroundService.onCreate`. Owns `MikaEngine` (UniFFI), implements `HostCallbacks`, exposes:
```kotlin
interface EngineRepository {
  val snapshot: StateFlow<EngineSnapshotUi>      // mapped from Rust snapshot (conflated)
  val events: SharedFlow<EngineEventUi>          // buffered, one-shot
  suspend fun submitText(text:String); fun startListening(); fun cancel(); fun pause(); fun resume()
  fun respondConfirmation(id:Long, approved:Boolean)
  suspend fun tasks(q:TaskQueryUi):List<TaskSummaryUi>; suspend fun trace(id:String):List<TraceEventUi>
  suspend fun exportTrace(id:String):String; suspend fun deleteTrace(id:String); suspend fun purgeTraces(days:Int?):Int
  suspend fun models():List<ModelStatusUi>; suspend fun importModel(id:String, uri:Uri):Result<ModelStatusUi>
  suspend fun verifyModel(id:String); suspend fun loadModel(id:String); suspend fun removeModel(id:String)
  suspend fun metrics():MetricsUi; suspend fun diagnostics():DiagnosticsUi
  suspend fun validateMacro(json:String):MacroValidationUi; suspend fun runMacro(id:String)
  fun applyConfig(cfg:EngineConfigUi):ConfigApplyUi
}
```
`RealEngineRepository` wraps `EngineHost`; `FakeEngineRepository` (debug only) scripts states for UI development (`docs/28`). ViewModels depend only on the interface.

## 4. MikaForegroundService
- Starts `EngineHost`, builds persistent notification (channel `mika_engine`): title “Mika”, text = real state label, actions **Stop** (calls `cancel()` and stops listening) and **Pause/Resume**. During tasks, text shows the current step title (real).
- Owns `AudioCapture` (`AudioRecord`, 16 kHz mono PCM16, 20 ms frames=320 samples, `VOICE_RECOGNITION` source) → ring buffer → `engine.pushAudio`. Computes RMS only if engine does not provide `input_level`.
- `START_STICKY`; restart re-inits engine; handles `ACTION_STOP` intent; foreground-service-type microphone only started from a visible-UI user action on Android 14+ (see start rules in docs).
- Battery exemption deep link from S08.

## 5. MikaAccessibilityService
Config: `canRetrieveWindowContent`, `canPerformGestures`, `canTakeScreenshot`, `flagReportViewIds`, `flagRetrieveInteractiveWindows`, events `typeWindowStateChanged|typeWindowContentChanged`, `notificationTimeout=100`.
- `MikaAccessibilityService.instance` (volatile, null when disabled). Connection state exposed as `StateFlow<Boolean>` to `DeviceInfo`.
- **TreeSnapshotter**: iterative traversal of `rootInActiveWindow` (and interactive windows if enabled) into flat `RawUiTree`; node cap 3000, depth 60; recycle/close nodes safely; returns `ObserveError.NoWindow` when null (retry 3× over 300 ms first).
- **ActionExecutor** executes `LoweredAction`:
  - node re-resolution: find by `view_id`+bounds, else by path, else by text+bounds; if not found → `NotFound`.
  - click/long-click/`ACTION_SET_TEXT`/scroll via `performAction`; gestures via `dispatchGesture`; globals via `performGlobalAction` (BACK/HOME/RECENTS/NOTIFICATIONS/QUICK_SETTINGS/TAKE_SCREENSHOT).
  - after action: wait for `TYPE_WINDOW_CONTENT_CHANGED`/`WINDOW_STATE_CHANGED` or 300 ms; honor `step_timeout_ms`; return `ActionResult`.
  - `set_toggle`: prefer system Settings panel intents (`Settings.Panel.*`) then tap; flashlight via `CameraManager.setTorchMode` (no UI needed); DND requires notification-policy access (surface as `Blocked(NeedsPermission)`).
- **ScreenshotProvider**: `AccessibilityService.takeScreenshot(DEFAULT_DISPLAY, …)` → `HardwareBuffer` → RGBA bytes; secure windows return error → `ObserveError.Secure`. MediaProjection is not used in v1.

## 6. Speaker (TTS)
Android `TextToSpeech` (offline voice required — detect missing voice data and surface in S28/S37). `say`, `stop`; honors `spoken_responses`. Earcon via `SoundPool` (bundled asset) honoring `earcon`.

## 7. DeviceInfo / PermissionChecker / AppCatalog
- Real permission checks (`checkSelfPermission`, `Settings.Secure.ENABLED_ACCESSIBILITY_SERVICES` + service connected, `NotificationManagerCompat.areNotificationsEnabled`, `PowerManager.isIgnoringBatteryOptimizations`). Re-check on `ON_RESUME`; never cache as true.
- `AppCatalog` lists launchable apps (label, package, icon) for denylist and `open_app` fuzzy resolution.
- `AdvancedProtection` helper per `11`.

## 8. Stores
`SettingsStore` (DataStore) holds all prefs and builds `EngineConfig`; `ConversationDb` (Room) optional chat history; macro files in `files/macros/*.json` (Rust validates); traces owned by Rust (`files/traces`).

## 9. UniFFI callback threading
Callbacks arrive on engine threads. `observe` ≤ 150 ms typical; `act` bounded by timeout. Hop to main only when required by APIs (a11y calls via service handler).

## 10. Quality
ktlint, detekt, Robolectric unit tests for snapshotter/mappers/stores, instrumented tests with `MikaTestApp` (known UI) for each action type.
