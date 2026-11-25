//! UniFFI bridge for Mika's cognitive core (`docs/09-uniffi-bridge.md`).

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

use mika_core::{
    BackendPref, ConfigApplyResult, ConfirmCategory, ConfirmPrefs, ConfirmationView, EngineConfig,
    EngineSnapshot, EngineState, EngineStatus, ErrorCode, MikaError as CoreError, OperatingMode,
    Outcome, Source, StepStatus, StepView, TaskQuery, TaskResult, TaskSummary, TaskView,
    VisionMode,
};

uniffi::setup_scaffolding!();

/// Returns the FFI contract version. Must match `BuildConfig.FFI_VERSION` in Kotlin.
#[uniffi::export]
pub fn ffi_version() -> u32 {
    1
}

/// Initializes Rust logging (no-op placeholder until `tracing`/`android_logger` is wired).
#[uniffi::export]
pub fn init_logging(_level: String) {}

/// Stable error returned across UniFFI.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum FfiError {
    #[error("[{code:?}] {message}")]
    Engine { code: FfiErrorCode, message: String },
    #[error("internal panic: {message}")]
    Internal { message: String },
}

impl From<CoreError> for FfiError {
    fn from(e: CoreError) -> Self {
        Self::Engine {
            code: e.code.into(),
            message: e.message,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum FfiErrorCode {
    ModelMissing,
    ModelChecksumMismatch,
    ModelLoadFailed,
    BackendUnavailable,
    ModelInferFailed,
    PlanParseError,
    A11yNotConnected,
    A11yRestricted,
    NoWindow,
    SecureWindow,
    ElementNotFound,
    ActionFailed,
    MicPermission,
    MicInUse,
    SpeechNotRecognized,
    NoTtsVoice,
    PolicyBlocked,
    Denylisted,
    UserRejected,
    ConfirmTimeout,
    Cancelled,
    StepLimit,
    StepTimeout,
    TaskTimeout,
    LoopDetected,
    ProcessDied,
    FfiVersionMismatch,
    NativeLibMissing,
    Internal,
    MacroInvalid,
    ModeUnsupported,
}

impl From<ErrorCode> for FfiErrorCode {
    fn from(c: ErrorCode) -> Self {
        match c {
            ErrorCode::ModelMissing => Self::ModelMissing,
            ErrorCode::ModelChecksumMismatch => Self::ModelChecksumMismatch,
            ErrorCode::ModelLoadFailed => Self::ModelLoadFailed,
            ErrorCode::BackendUnavailable => Self::BackendUnavailable,
            ErrorCode::ModelInferFailed => Self::ModelInferFailed,
            ErrorCode::PlanParseError => Self::PlanParseError,
            ErrorCode::A11yNotConnected => Self::A11yNotConnected,
            ErrorCode::A11yRestricted => Self::A11yRestricted,
            ErrorCode::NoWindow => Self::NoWindow,
            ErrorCode::SecureWindow => Self::SecureWindow,
            ErrorCode::ElementNotFound => Self::ElementNotFound,
            ErrorCode::ActionFailed => Self::ActionFailed,
            ErrorCode::MicPermission => Self::MicPermission,
            ErrorCode::MicInUse => Self::MicInUse,
            ErrorCode::SpeechNotRecognized => Self::SpeechNotRecognized,
            ErrorCode::NoTtsVoice => Self::NoTtsVoice,
            ErrorCode::PolicyBlocked => Self::PolicyBlocked,
            ErrorCode::Denylisted => Self::Denylisted,
            ErrorCode::UserRejected => Self::UserRejected,
            ErrorCode::ConfirmTimeout => Self::ConfirmTimeout,
            ErrorCode::Cancelled => Self::Cancelled,
            ErrorCode::StepLimit => Self::StepLimit,
            ErrorCode::StepTimeout => Self::StepTimeout,
            ErrorCode::TaskTimeout => Self::TaskTimeout,
            ErrorCode::LoopDetected => Self::LoopDetected,
            ErrorCode::ProcessDied => Self::ProcessDied,
            ErrorCode::FfiVersionMismatch => Self::FfiVersionMismatch,
            ErrorCode::NativeLibMissing => Self::NativeLibMissing,
            ErrorCode::Internal => Self::Internal,
            ErrorCode::MacroInvalid => Self::MacroInvalid,
            ErrorCode::ModeUnsupported => Self::ModeUnsupported,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum FfiOperatingMode {
    Full,
    Deterministic,
    VoiceOnly,
}

impl From<OperatingMode> for FfiOperatingMode {
    fn from(m: OperatingMode) -> Self {
        match m {
            OperatingMode::Full => Self::Full,
            OperatingMode::Deterministic => Self::Deterministic,
            OperatingMode::VoiceOnly => Self::VoiceOnly,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum FfiEngineState {
    Idle,
    WakeDetected,
    Listening,
    Transcribing,
    Understanding,
    Planning,
    Observing,
    Executing,
    Verifying,
    AwaitingConfirmation,
    Completed,
    Failed,
    Cancelled,
}

impl From<EngineState> for FfiEngineState {
    fn from(s: EngineState) -> Self {
        match s {
            EngineState::Idle => Self::Idle,
            EngineState::WakeDetected => Self::WakeDetected,
            EngineState::Listening => Self::Listening,
            EngineState::Transcribing => Self::Transcribing,
            EngineState::Understanding => Self::Understanding,
            EngineState::Planning => Self::Planning,
            EngineState::Observing => Self::Observing,
            EngineState::Executing => Self::Executing,
            EngineState::Verifying => Self::Verifying,
            EngineState::AwaitingConfirmation => Self::AwaitingConfirmation,
            EngineState::Completed => Self::Completed,
            EngineState::Failed => Self::Failed,
            EngineState::Cancelled => Self::Cancelled,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum FfiEngineStatus {
    Initializing,
    Ready,
    Paused,
    Error { code: FfiErrorCode, message: String },
}

impl From<EngineStatus> for FfiEngineStatus {
    fn from(s: EngineStatus) -> Self {
        match s {
            EngineStatus::Initializing => Self::Initializing,
            EngineStatus::Ready => Self::Ready,
            EngineStatus::Paused => Self::Paused,
            EngineStatus::Error { code, message } => Self::Error {
                code: code.into(),
                message,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum FfiSource {
    Voice,
    Text,
    Macro,
    Fast,
}

impl From<Source> for FfiSource {
    fn from(s: Source) -> Self {
        match s {
            Source::Voice => Self::Voice,
            Source::Text => Self::Text,
            Source::Macro => Self::Macro,
            Source::Fast => Self::Fast,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum FfiStepStatus {
    Pending,
    InProgress,
    Done,
    Failed,
    WaitingUser,
    Skipped,
}

impl From<StepStatus> for FfiStepStatus {
    fn from(s: StepStatus) -> Self {
        match s {
            StepStatus::Pending => Self::Pending,
            StepStatus::InProgress => Self::InProgress,
            StepStatus::Done => Self::Done,
            StepStatus::Failed => Self::Failed,
            StepStatus::WaitingUser => Self::WaitingUser,
            StepStatus::Skipped => Self::Skipped,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum FfiOutcome {
    Completed,
    Failed,
    Cancelled,
}

impl From<Outcome> for FfiOutcome {
    fn from(o: Outcome) -> Self {
        match o {
            Outcome::Completed => Self::Completed,
            Outcome::Failed => Self::Failed,
            Outcome::Cancelled => Self::Cancelled,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum FfiConfirmCategory {
    Send,
    Payment,
    Delete,
    Uninstall,
    Password,
    Permission,
    PublicPost,
    FinancialApp,
}

impl From<ConfirmCategory> for FfiConfirmCategory {
    fn from(c: ConfirmCategory) -> Self {
        match c {
            ConfirmCategory::Send => Self::Send,
            ConfirmCategory::Payment => Self::Payment,
            ConfirmCategory::Delete => Self::Delete,
            ConfirmCategory::Uninstall => Self::Uninstall,
            ConfirmCategory::Password => Self::Password,
            ConfirmCategory::Permission => Self::Permission,
            ConfirmCategory::PublicPost => Self::PublicPost,
            ConfirmCategory::FinancialApp => Self::FinancialApp,
        }
    }
}

impl From<FfiConfirmCategory> for ConfirmCategory {
    fn from(c: FfiConfirmCategory) -> Self {
        match c {
            FfiConfirmCategory::Send => Self::Send,
            FfiConfirmCategory::Payment => Self::Payment,
            FfiConfirmCategory::Delete => Self::Delete,
            FfiConfirmCategory::Uninstall => Self::Uninstall,
            FfiConfirmCategory::Password => Self::Password,
            FfiConfirmCategory::Permission => Self::Permission,
            FfiConfirmCategory::PublicPost => Self::PublicPost,
            FfiConfirmCategory::FinancialApp => Self::FinancialApp,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct FfiStepView {
    pub index: u32,
    pub title: String,
    pub status: FfiStepStatus,
    pub detail: Option<String>,
    pub duration_ms: Option<u32>,
}

impl From<StepView> for FfiStepView {
    fn from(s: StepView) -> Self {
        Self {
            index: s.index,
            title: s.title,
            status: s.status.into(),
            detail: s.detail,
            duration_ms: s.duration_ms,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct FfiTaskResult {
    pub outcome: FfiOutcome,
    pub summary: String,
    pub failure: Option<FfiErrorCode>,
}

impl From<TaskResult> for FfiTaskResult {
    fn from(r: TaskResult) -> Self {
        Self {
            outcome: r.outcome.into(),
            summary: r.summary,
            failure: r.failure.map(Into::into),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct FfiTaskView {
    pub task_id: String,
    pub command: String,
    pub source: FfiSource,
    pub target_app: Option<String>,
    pub started_ms: u64,
    pub finished_ms: Option<u64>,
    pub steps: Vec<FfiStepView>,
    pub planned_total: Option<u32>,
    pub result: Option<FfiTaskResult>,
}

impl From<TaskView> for FfiTaskView {
    fn from(t: TaskView) -> Self {
        Self {
            task_id: t.task_id,
            command: t.command,
            source: t.source.into(),
            target_app: t.target_app,
            started_ms: t.started_ms,
            finished_ms: t.finished_ms,
            steps: t.steps.into_iter().map(Into::into).collect(),
            planned_total: t.planned_total,
            result: t.result.map(Into::into),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct FfiConfirmationView {
    pub request_id: u64,
    pub category: FfiConfirmCategory,
    pub action_text: String,
    pub target_app: String,
    pub content: Option<String>,
    pub reason: String,
    pub expires_ms: u64,
}

impl From<ConfirmationView> for FfiConfirmationView {
    fn from(c: ConfirmationView) -> Self {
        Self {
            request_id: c.request_id,
            category: c.category.into(),
            action_text: c.action_text,
            target_app: c.target_app,
            content: c.content,
            reason: c.reason,
            expires_ms: c.expires_ms,
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct FfiEngineSnapshot {
    pub status: FfiEngineStatus,
    pub mode: FfiOperatingMode,
    pub state: FfiEngineState,
    pub task: Option<FfiTaskView>,
    pub mic_active: bool,
    pub input_level: Option<f32>,
    pub models_loaded: u8,
    pub models_required: u8,
    pub confirmation: Option<FfiConfirmationView>,
    pub seq: u64,
}

impl From<EngineSnapshot> for FfiEngineSnapshot {
    fn from(s: EngineSnapshot) -> Self {
        Self {
            status: s.status.into(),
            mode: s.mode.into(),
            state: s.state.into(),
            task: s.task.map(Into::into),
            mic_active: s.mic_active,
            input_level: s.input_level,
            models_loaded: s.models_loaded,
            models_required: s.models_required,
            confirmation: s.confirmation.map(Into::into),
            seq: s.seq,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum FfiVisionMode {
    Auto,
    Always,
    Never,
}

impl From<FfiVisionMode> for VisionMode {
    fn from(v: FfiVisionMode) -> Self {
        match v {
            FfiVisionMode::Auto => Self::Auto,
            FfiVisionMode::Always => Self::Always,
            FfiVisionMode::Never => Self::Never,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum FfiBackendPref {
    Auto,
    Gpu,
    Cpu,
}

impl From<FfiBackendPref> for BackendPref {
    fn from(b: FfiBackendPref) -> Self {
        match b {
            FfiBackendPref::Auto => Self::Auto,
            FfiBackendPref::Gpu => Self::Gpu,
            FfiBackendPref::Cpu => Self::Cpu,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct FfiConfirmPrefs {
    pub send: bool,
    pub payment: bool,
    pub delete: bool,
    pub uninstall: bool,
    pub password: bool,
    pub permission: bool,
    pub public_post: bool,
    pub financial_app: bool,
}

impl From<FfiConfirmPrefs> for ConfirmPrefs {
    fn from(p: FfiConfirmPrefs) -> Self {
        Self {
            send: p.send,
            payment: p.payment,
            delete: p.delete,
            uninstall: p.uninstall,
            password: p.password,
            permission: p.permission,
            public_post: p.public_post,
            financial_app: p.financial_app,
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct FfiEngineConfig {
    pub models_dir: String,
    pub traces_dir: String,
    pub macros_dir: String,
    pub wake_enabled: bool,
    pub wake_sensitivity: f32,
    pub wake_phrase: String,
    pub spoken_responses: bool,
    pub earcon: bool,
    pub vision_mode: FfiVisionMode,
    pub judge_enabled: bool,
    pub judge_threshold: f32,
    pub backend_pref: FfiBackendPref,
    pub lazy_load_models: bool,
    pub max_steps: u32,
    pub step_timeout_ms: u32,
    pub task_timeout_ms: u32,
    pub confirmation_timeout_ms: u32,
    pub loop_detection: bool,
    pub retry_max: u32,
    pub confirm: FfiConfirmPrefs,
    pub locked_categories: Vec<FfiConfirmCategory>,
    pub app_denylist: Vec<String>,
    pub trace_enabled: bool,
    pub trace_retention_days: u32,
    pub redact_text: bool,
    pub debug_logging: bool,
}

impl From<FfiEngineConfig> for EngineConfig {
    fn from(c: FfiEngineConfig) -> Self {
        Self {
            models_dir: c.models_dir,
            traces_dir: c.traces_dir,
            macros_dir: c.macros_dir,
            wake_enabled: c.wake_enabled,
            wake_sensitivity: c.wake_sensitivity,
            wake_phrase: c.wake_phrase,
            spoken_responses: c.spoken_responses,
            earcon: c.earcon,
            vision_mode: c.vision_mode.into(),
            judge_enabled: c.judge_enabled,
            judge_threshold: c.judge_threshold,
            backend_pref: c.backend_pref.into(),
            lazy_load_models: c.lazy_load_models,
            max_steps: c.max_steps,
            step_timeout_ms: c.step_timeout_ms,
            task_timeout_ms: c.task_timeout_ms,
            confirmation_timeout_ms: c.confirmation_timeout_ms,
            loop_detection: c.loop_detection,
            retry_max: c.retry_max,
            confirm: c.confirm.into(),
            locked_categories: c.locked_categories.into_iter().map(Into::into).collect(),
            app_denylist: c.app_denylist,
            trace_enabled: c.trace_enabled,
            trace_retention_days: c.trace_retention_days,
            redact_text: c.redact_text,
            debug_logging: c.debug_logging,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct FfiConfigApplyResult {
    pub applied: Vec<String>,
    pub requires_restart: Vec<String>,
}

impl From<ConfigApplyResult> for FfiConfigApplyResult {
    fn from(r: ConfigApplyResult) -> Self {
        Self {
            applied: r.applied,
            requires_restart: r.requires_restart,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct FfiTaskSummary {
    pub task_id: String,
    pub command: String,
    pub source: FfiSource,
    pub target_app: Option<String>,
    pub started_ms: u64,
    pub duration_ms: u64,
    pub step_count: u32,
    pub outcome: FfiOutcome,
    pub summary: String,
    pub failure: Option<FfiErrorCode>,
}

impl From<TaskSummary> for FfiTaskSummary {
    fn from(s: TaskSummary) -> Self {
        Self {
            task_id: s.task_id,
            command: s.command,
            source: s.source.into(),
            target_app: s.target_app,
            started_ms: s.started_ms,
            duration_ms: s.duration_ms,
            step_count: s.step_count,
            outcome: s.outcome.into(),
            summary: s.summary,
            failure: s.failure.map(Into::into),
        }
    }
}

/// Foreign callback implemented by Kotlin `EngineHost`.
#[uniffi::export(with_foreign)]
pub trait FfiEngineListener: Send + Sync {
    fn on_snapshot(&self, snapshot: FfiEngineSnapshot);
    fn on_spoke(&self, text: String);
    fn on_task_finished(&self, summary: FfiTaskSummary);
}

struct ListenerBridge {
    inner: Arc<dyn FfiEngineListener>,
}

impl mika_core::EngineListener for ListenerBridge {
    fn on_snapshot(&self, snapshot: EngineSnapshot) {
        self.inner.on_snapshot(snapshot.into());
    }

    fn on_event(&self, event: mika_core::EngineEvent) {
        match event {
            mika_core::EngineEvent::Spoke(text) => self.inner.on_spoke(text),
            mika_core::EngineEvent::TaskFinished(summary) => {
                self.inner.on_task_finished(summary.into())
            }
            _ => {}
        }
    }
}

/// Foreign callback implemented by Kotlin `AppCatalog`.
#[uniffi::export(with_foreign)]
pub trait FfiAppCatalog: Send + Sync {
    fn resolve_package(&self, name: String) -> Option<String>;
}

struct AppCatalogBridge {
    inner: Arc<dyn FfiAppCatalog>,
}

impl mika_core::AppCatalog for AppCatalogBridge {
    fn installed_apps(&self) -> Vec<mika_core::AppInfo> {
        Vec::new()
    }

    fn resolve(&self, name: String) -> Option<mika_core::AppInfo> {
        self.inner
            .resolve_package(name.clone())
            .map(|package| mika_core::AppInfo {
                label: name,
                package,
            })
    }
}

/// Foreign callback implemented by Kotlin `DeviceInfo`.
#[uniffi::export(with_foreign)]
pub trait FfiDeviceInfo: Send + Sync {
    fn aapm_enabled(&self) -> Option<bool>;
    fn a11y_connected(&self) -> bool;
    fn mic_available(&self) -> bool;
}

struct DeviceInfoBridge {
    inner: Arc<dyn FfiDeviceInfo>,
}

impl mika_core::DeviceInfo for DeviceInfoBridge {
    fn aapm_enabled(&self) -> Option<bool> {
        self.inner.aapm_enabled()
    }
    fn a11y_connected(&self) -> bool {
        self.inner.a11y_connected()
    }
    fn mic_available(&self) -> bool {
        self.inner.mic_available()
    }
    fn battery_pct(&self) -> Option<u8> {
        None
    }
    fn thermal_status(&self) -> Option<u8> {
        None
    }
}

struct NoopObserver;
impl mika_core::Observer for NoopObserver {
    fn capture_ui(&self) -> Result<mika_core::RawUiTree, CoreError> {
        Err(CoreError::new(
            ErrorCode::A11yNotConnected,
            "Observer not attached",
        ))
    }
    fn capture_screenshot(&self) -> Result<mika_core::Screenshot, CoreError> {
        Err(CoreError::new(
            ErrorCode::NoWindow,
            "Screenshot observer not attached",
        ))
    }
    fn foreground_package(&self) -> String {
        String::new()
    }
}

struct NoopActuator;
impl mika_core::Actuator for NoopActuator {
    fn perform(&self, _action: mika_core::LoweredAction) -> mika_core::ActionResult {
        mika_core::ActionResult::Failed("Actuator not attached".into())
    }
}

struct NoopSpeaker;
impl mika_core::Speaker for NoopSpeaker {
    fn say(&self, _text: String) {}
    fn stop(&self) {}
}

/// Main UniFFI engine handle exposed to Kotlin.
#[derive(uniffi::Object)]
pub struct MikaEngineHandle {
    inner: Arc<mika_core::MikaEngine>,
}

#[uniffi::export]
impl MikaEngineHandle {
    #[uniffi::constructor]
    pub fn new(
        cfg: FfiEngineConfig,
        listener: Arc<dyn FfiEngineListener>,
        apps: Arc<dyn FfiAppCatalog>,
        device: Arc<dyn FfiDeviceInfo>,
    ) -> Result<Arc<Self>, FfiError> {
        catch_unwind(AssertUnwindSafe(|| {
            let host = mika_core::HostCallbacks {
                observer: Arc::new(NoopObserver),
                actuator: Arc::new(NoopActuator),
                speaker: Arc::new(NoopSpeaker),
                listener: Arc::new(ListenerBridge { inner: listener }),
                apps: Arc::new(AppCatalogBridge { inner: apps }),
                device: Arc::new(DeviceInfoBridge { inner: device }),
            };
            let engine = mika_core::MikaEngine::new(cfg.into(), host)?;
            Ok(Arc::new(Self { inner: engine }))
        }))
        .map_err(|_| FfiError::Internal {
            message: "panic in MikaEngineHandle::new".into(),
        })?
    }

    pub fn shutdown(&self) {
        let _ = catch_unwind(AssertUnwindSafe(|| self.inner.shutdown()));
    }

    pub fn update_config(&self, cfg: FfiEngineConfig) -> FfiConfigApplyResult {
        self.inner.update_config(cfg.into()).into()
    }

    pub fn pause(&self) {
        self.inner.pause();
    }

    pub fn resume(&self) {
        self.inner.resume();
    }

    pub fn start_listening(&self) {
        self.inner.start_listening();
    }

    pub fn submit_text(&self, text: String) {
        self.inner.submit_text(text);
    }

    pub fn cancel(&self) {
        self.inner.cancel();
    }

    pub fn respond_confirmation(&self, request_id: u64, approved: bool) {
        self.inner.respond_confirmation(request_id, approved);
    }

    pub fn snapshot(&self) -> FfiEngineSnapshot {
        self.inner.snapshot().into()
    }

    pub fn list_tasks(&self) -> Vec<FfiTaskSummary> {
        self.inner
            .list_tasks(TaskQuery::default())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn delete_trace(&self, task_id: String) -> Result<(), FfiError> {
        self.inner.delete_trace(task_id).map_err(Into::into)
    }

    pub fn purge_traces(&self, older_than_days: Option<u32>) -> u32 {
        self.inner.purge_traces(older_than_days)
    }
}
