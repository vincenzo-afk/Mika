# 28 — Reference Code Skeletons

Illustrative starting points. **They are not compile-verified** — build them, fix, and log deviations. Versions to be pinned in Phase 0.

## Rust: workspace `Cargo.toml`
```toml
[workspace]
resolver = "2"
members = ["rust/mika-actions","rust/mika-pruner","rust/mika-models","rust/mika-core","rust/mika-ffi","rust/mika-cli"]
[workspace.dependencies]
serde = { version="1", features=["derive"] }
serde_json = "1"
schemars = "0.8"
thiserror = "1"
crossbeam-channel = "0.5"
```

## Rust: `mika-core/src/state.rs`
```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EngineState { Idle, WakeDetected, Listening, Transcribing, Understanding, Planning,
  Observing, Executing, Verifying, AwaitingConfirmation, Completed, Failed, Cancelled }

impl EngineState {
  pub fn is_terminal(self) -> bool { matches!(self, Self::Completed|Self::Failed|Self::Cancelled) }
  pub fn is_active(self) -> bool { !matches!(self, Self::Idle) && !self.is_terminal() }
}
```
Transition test (pure):
```rust
#[test] fn cancel_from_any_active_state() {
  for s in ALL_ACTIVE { let mut o = Orchestrator::test(s); let fx = o.step(Event::Cancel);
    assert_eq!(o.state(), EngineState::Cancelled); assert!(fx.iter().any(|e| matches!(e, Effect::Finish(_)))); } }
```

## Rust: policy classification (sketch)
```rust
pub fn classify(action:&Action, target:&TargetInfo, prefs:&ConfirmPrefs) -> Decision {
  if denylist::contains(&target.package) { return Decision::Block(ErrorCode::Denylisted) }
  if let Some(cat) = categories::detect(action, target) {
     if prefs.requires(cat) { return Decision::Confirm(cat) } }
  Decision::Allow }
```

## Rust: FFI export (proc-macro)
```rust
uniffi::setup_scaffolding!();
#[uniffi::export(with_foreign)] pub trait Observer: Send+Sync { fn capture_ui(&self)->Result<RawUiTree,ObserveError>; /* … */ }
#[derive(uniffi::Object)] pub struct MikaEngine { inner: Arc<mika_core::Engine> }
#[uniffi::export] impl MikaEngine {
  #[uniffi::constructor] pub fn new(cfg:EngineConfig, host:HostCallbacks)->Result<Arc<Self>,MikaError>{ /* catch_unwind */ }
  pub fn cancel(&self){ self.inner.cancel() } /* … */ }
```

## Kotlin: Gradle essentials (`app/build.gradle.kts`)
```kotlin
android { namespace="ai.mika"; compileSdk=35
  defaultConfig { applicationId="ai.mika.assistant"; minSdk=30; targetSdk=35; versionCode=1; versionName="0.1.0"
    buildConfigField("int","FFI_VERSION","1"); ndk { abiFilters += listOf("arm64-v8a") } }
  flavorDimensions += "dist"
  productFlavors { create("offline"){ dimension="dist" }; create("withDownloader"){ dimension="dist" } }
  buildFeatures { compose=true; buildConfig=true }
  buildTypes { release { isMinifyEnabled=true; isShrinkResources=true } }
}
dependencies { implementation(platform(libs.compose.bom)); implementation(libs.bundles.compose); implementation(libs.navigation.compose)
  implementation(libs.hilt.android); ksp(libs.hilt.compiler); implementation(libs.datastore.preferences)
  implementation(libs.room.runtime); ksp(libs.room.compiler); implementation("net.java.dev.jna:jna:5.14.0@aar")
  debugImplementation(libs.compose.ui.tooling) }
```
`src/offline/AndroidManifest.xml` has no INTERNET; `src/withDownloader/AndroidManifest.xml` adds it.

## Kotlin: UI models & repository
```kotlin
enum class EngineStateUi { Idle, WakeDetected, Listening, Transcribing, Understanding, Planning, Observing, Executing, Verifying, AwaitingConfirmation, Completed, Failed, Cancelled }
data class EngineSnapshotUi(val status:EngineStatusUi, val mode:ModeUi, val state:EngineStateUi, val task:TaskUi?, val micActive:Boolean,
  val inputLevel:Float?, val modelsLoaded:Int, val modelsRequired:Int, val confirmation:ConfirmationUi?, val seq:Long)
```
Mapper unit test asserts every Rust enum variant maps (exhaustive `when`, no `else`).

## Kotlin: ViewModel pattern
```kotlin
@HiltViewModel class HomeViewModel @Inject constructor(private val engine: EngineRepository, perms: PermissionStatusRepository) : ViewModel() {
  val ui: StateFlow<HomeUiState> = combine(engine.snapshot, perms.status, recent) { s,p,r -> HomeUiState.from(s,p,r) }
    .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), HomeUiState.Loading)
  fun onEvent(e: HomeEvent) = when (e) { HomeEvent.MicTapped -> if (ui.value.listening) engine.cancel() else engine.startListening() ; /* … */ }
}
```

## Kotlin: Theme tokens
```kotlin
@Immutable data class MikaColors(val background:Color, val surface:Color, val surfaceElevated:Color, val border:Color, val accent:Color,
  val onAccent:Color, val textPrimary:Color, val textSecondary:Color, val textDisabled:Color, val success:Color, val warning:Color, val error:Color, val info:Color)
val DarkColors = MikaColors(Color(0xFF090B0A), Color(0xFF151A17), Color(0xFF262D29), Color(0xFF2F3833), Color(0xFF9AE6B4), Color(0xFF07130C),
  Color(0xFFE8EEEA), Color(0xFF9AA7A0), Color(0xFF5C6862), Color(0xFF9AE6B4), Color(0xFFF2C46D), Color(0xFFF28B82), Color(0xFF8AB4F8))
```

## Android XML
`res/xml/accessibility_service_config.xml`
```xml
<accessibility-service xmlns:android="http://schemas.android.com/apk/res/android"
  android:accessibilityEventTypes="typeWindowStateChanged|typeWindowContentChanged"
  android:accessibilityFeedbackType="feedbackGeneric" android:notificationTimeout="100"
  android:canRetrieveWindowContent="true" android:canPerformGestures="true" android:canTakeScreenshot="true"
  android:accessibilityFlags="flagReportViewIds|flagRetrieveInteractiveWindows"
  android:description="@string/a11y_description" android:settingsActivity="ai.mika.MikaActivity"/>
```
Manifest snippets: foreground service `android:foregroundServiceType="microphone"`; accessibility service with `android:permission="android.permission.BIND_ACCESSIBILITY_SERVICE"` and intent filter `android.accessibilityservice.AccessibilityService`; `android:allowBackup="false"`.

## Debug-only FakeEngine
`FakeEngineRepository` (in `src/debug`) exposes scenarios: `QuickOpenSettings`, `MultiStepWithConfirmation`, `FailureNotFound`, `A11yLost`, `ModelsMissing`, `ModeDeterministic`, `EngineError`. It emits `EngineSnapshotUi` sequences with realistic timing and is selectable from a debug menu. Not present in release.
