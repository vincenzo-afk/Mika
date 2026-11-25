# 04 — Rust Core (`mika-core`)

The core is the single source of truth for engine state, policy, traces, model status, and macros. Compose renders what it reports.

## 1. Engine surface (exposed via UniFFI, see `09`)
```rust
pub struct MikaEngine { /* owns orchestrator thread, trace store, model manager, metrics */ }
impl MikaEngine {
  // lifecycle
  pub fn new(cfg: EngineConfig, host: HostCallbacks) -> Result<Arc<Self>, MikaError>;
  pub fn shutdown(&self);
  pub fn update_config(&self, cfg: EngineConfig) -> ConfigApplyResult;   // hot-apply or requires_restart
  pub fn pause(&self);  pub fn resume(&self);                            // pause = wake word off (Home "Paused")
  // input
  pub fn push_audio(&self, pcm16_mono_16k: Vec<i16>);                    // non-blocking, 20 ms frames
  pub fn start_listening(&self);                                         // mic button (skip wake word)
  pub fn submit_text(&self, text: String);                               // typed command
  pub fn run_macro(&self, macro_id: String);
  pub fn cancel(&self);                                                  // kill switch, <200 ms
  pub fn respond_confirmation(&self, request_id: u64, approved: bool);
  // state
  pub fn snapshot(&self) -> EngineSnapshot;
  // queries (Activity / Models / Diagnostics / Macros)
  pub fn list_tasks(&self, q: TaskQuery) -> Vec<TaskSummary>;
  pub fn get_trace(&self, task_id: String) -> Result<Vec<TraceEvent>, MikaError>;
  pub fn export_trace(&self, task_id: String) -> Result<String /*JSONL*/, MikaError>;
  pub fn delete_trace(&self, task_id: String) -> Result<(), MikaError>;
  pub fn purge_traces(&self, older_than_days: Option<u32>) -> u32;
  pub fn models(&self) -> Vec<ModelStatus>;
  pub fn model_import(&self, id: ModelId, path: String) -> Result<ModelStatus, MikaError>;
  pub fn model_verify(&self, id: ModelId) -> Result<ModelStatus, MikaError>;
  pub fn model_load(&self, id: ModelId) -> Result<ModelStatus, MikaError>;
  pub fn model_remove(&self, id: ModelId) -> Result<(), MikaError>;
  pub fn metrics(&self) -> MetricsSnapshot;
  pub fn diagnostics(&self) -> DiagnosticsReport;
  pub fn validate_macro(&self, json: String) -> MacroValidation;
  pub fn app_policy(&self) -> PolicyView;       // denylist, categories, locks
}
```

## 2. Host callbacks (implemented in Kotlin)
```rust
pub struct HostCallbacks { pub observer: Arc<dyn Observer>, pub actuator: Arc<dyn Actuator>,
  pub speaker: Arc<dyn Speaker>, pub listener: Arc<dyn EngineListener>, pub apps: Arc<dyn AppCatalog>, pub device: Arc<dyn DeviceInfo> }

trait Observer  { fn capture_ui(&self)->Result<RawUiTree,ObserveError>; fn capture_screenshot(&self)->Result<Screenshot,ObserveError>; fn foreground_package(&self)->String; }
trait Actuator  { fn perform(&self, a: LoweredAction)->ActionResult; }
trait Speaker   { fn say(&self, text:String); fn stop(&self); }
trait EngineListener { fn on_snapshot(&self, s:EngineSnapshot); fn on_event(&self, e:EngineEvent); }
trait AppCatalog{ fn installed_apps(&self)->Vec<AppInfo>; fn resolve(&self, name:String)->Option<AppInfo>; }   // label+package
trait DeviceInfo{ fn aapm_enabled(&self)->Option<bool>; fn a11y_connected(&self)->bool; fn mic_available(&self)->bool; fn battery_pct(&self)->Option<u8>; fn thermal_status(&self)->Option<u8>; }
```
Confirmation prompts are **events** (`EngineEvent::ConfirmationRequested`), not Speaker methods; UI and Speaker both react.

## 3. State model (UI renders this)
```rust
pub enum EngineStatus { Initializing, Ready, Paused, Error{ code: ErrorCode, message: String } }
pub enum OperatingMode { Full, Deterministic, VoiceOnly }          // see doc 11
pub enum EngineState {                                              // 13 distinct UI states (S12–S17)
  Idle, WakeDetected, Listening, Transcribing, Understanding, Planning,
  Observing, Executing, Verifying, AwaitingConfirmation, Completed, Failed, Cancelled }

pub struct EngineSnapshot {
  pub status: EngineStatus, pub mode: OperatingMode, pub state: EngineState,
  pub task: Option<TaskView>,                 // current or last-finished task (cleared after UI ack or timeout)
  pub mic_active: bool, pub input_level: Option<f32>,   // RMS 0..1 from real audio; None if unavailable
  pub models_loaded: u8, pub models_required: u8,
  pub confirmation: Option<ConfirmationView>,
  pub seq: u64 }                              // monotonic, for ordering/dedup
pub struct TaskView { pub task_id:String, pub command:String, pub source:Source /*Voice|Text|Macro|Fast*/,
  pub target_app:Option<String>, pub started_ms:u64, pub finished_ms:Option<u64>,
  pub steps:Vec<StepView>, pub planned_total:Option<u32> /* Some only for macros/known plans */,
  pub result:Option<TaskResult> }
pub struct StepView { pub index:u32, pub title:String, pub status:StepStatus /*Pending|InProgress|Done|Failed|WaitingUser|Skipped*/, pub detail:Option<String>, pub duration_ms:Option<u32> }
pub struct ConfirmationView { pub request_id:u64, pub category:ConfirmCategory, pub action_text:String, pub target_app:String, pub content:Option<String>, pub reason:String, pub expires_ms:u64 }
pub struct TaskResult { pub outcome:Outcome /*Completed|Failed|Cancelled*/, pub summary:String, pub failure:Option<ErrorCode> }
```
**Honesty rule:** in model-driven tasks Needle plans one action at a time, so `planned_total` is `None` and the UI shows completed steps + "Next step is decided after observing the screen". Pending steps appear only for macros/fast-path plans where the list is truly known.

### Mapping EngineState → Home label (S11)
`Ready`: Idle & status Ready · `Listening`: WakeDetected|Listening · `Processing`: Transcribing|Understanding|Planning|Observing|Verifying · `Executing`: Executing · `Paused`: status Paused · `Awaiting approval`: AwaitingConfirmation · terminal states shown 3 s as result then Idle.

## 4. Orchestrator transitions
```
Idle ─wake/mic─▶ WakeDetected ─▶ Listening ─final text─▶ Transcribing ─▶ Understanding
Understanding ─fast/macro─▶ Executing
Understanding ─needs model─▶ Planning ─▶ Observing ─▶ Planning(decide) ─▶ Executing
Executing ─policy: sensitive─▶ AwaitingConfirmation ─approve─▶ Executing | ─reject/timeout─▶ Cancelled
Executing ─▶ Verifying ─▶ Observing (loop) | Completed | Failed
Any ─cancel─▶ Cancelled      Any ─fatal─▶ Failed(+ status Error if engine-level)
Completed|Failed|Cancelled ─▶ Idle (after result hold)
```
Implement as pure `fn step(&mut self, ev: Event) -> Vec<Effect>`; effects executed by the runtime. This enables deterministic replay tests (`docs/13`).

`Event`: `Wake, MicStart, Transcript(String), Routed(Route), Screen(PrunedScreen), Vision(VisionContext), Plan(ToolCall), Judge(Vec<..>), PolicyDecision(..), ActionDone(ActionResult), Confirmation{id,approved}, StepTimeout, TaskTimeout, Cancel, Fatal(MikaError)`.
`Effect`: `StartSTT, CaptureUi, CaptureShot, RunVision, RunNeedle, RunLaya, Perform(LoweredAction), Speak(String), EmitEvent(EngineEvent), Trace(TraceEvent), StartTimer(..), Finish(TaskResult)`.

## 5. Limits & loop control (from `EngineConfig`)
Hard limits: `max_steps`, `step_timeout_ms`, `task_timeout_ms`, `confirmation_timeout_ms` (default 30 000 → Cancelled). Loop detection: same `(screen_hash, action)` twice → one alternative (scroll/back), then fail with `LoopDetected`. Retry policy: `retry_policy {max_retries_per_step: 1, backoff_ms: 300}`.

## 6. EngineConfig (every UI setting maps here — no decorative settings)
```rust
pub struct EngineConfig {
  pub models_dir: String, pub traces_dir: String, pub macros_dir: String,
  // voice
  pub wake_enabled: bool, pub wake_sensitivity: f32 /*0..1*/, pub wake_phrase: String,   // phrase editable only if Whistle supports (verify)
  pub spoken_responses: bool, pub earcon: bool,
  // ai
  pub vision_mode: VisionMode /*Auto|Always|Never*/, pub judge_enabled: bool, pub judge_threshold: f32 /*0.6*/, pub backend_pref: BackendPref /*Auto|Gpu|Cpu*/,
  pub lazy_load_models: bool,
  // automation
  pub max_steps: u32 /*15*/, pub step_timeout_ms: u32 /*8000*/, pub task_timeout_ms: u32 /*90000*/,
  pub loop_detection: bool, pub retry_policy: RetryPolicy,
  // safety
  pub confirm: ConfirmPrefs, pub app_denylist: Vec<String>,
  // privacy
  pub trace_enabled: bool, pub trace_retention_days: u32 /*30; 0 = keep none beyond session*/, pub redact_text: bool /*true*/, pub debug_logging: bool }
pub struct ConfigApplyResult { pub applied: Vec<String>, pub requires_restart: Vec<String> }
```
Defaults in `schemas/engine-config.schema.json`.

## 7. Events (`EngineEvent`)
`ConfirmationRequested(ConfirmationView)`, `ConfirmationResolved{id,approved|timeout}`, `Spoke(String)`, `ModelStatusChanged(ModelStatus)`, `ModeChanged(OperatingMode)`, `TaskFinished(TaskSummary)`, `Warning(WarningCode)`, `EngineError(ErrorCode)`. Snapshot is the state channel (conflated); events are the one-shot channel.

## 8. Errors
`MikaError` (thiserror) with stable `ErrorCode` enum shared with Kotlin (catalog in `27`). FFI entry points use `catch_unwind` and return `MikaError::Internal` + set `EngineStatus::Error` for unrecoverable cases.

## 9. Performance rules
No allocation in `push_audio` hot path; pruner/router allocation-light (`criterion` benches); models loaded once, Mirage/Laya lazily (`lazy_load_models`); metrics sampled with atomics.

## 10. Module map
`engine.rs` runtime · `state.rs` enums/views · `config.rs` · `events.rs` · `router/{normalize,fast,macros}.rs` · `policy/{validate,categories,denylist,redact}.rs` · `trace/{writer,store,summary}.rs` · `metrics.rs` · `error.rs`.
