//! One-shot engine events emitted to the UI and host (`docs/04-rust-core.md` §7).

use serde::{Deserialize, Serialize};

use crate::error::ErrorCode;
use crate::state::{ConfirmationView, OperatingMode, Outcome, Source};
use mika_models::ModelStatus;

/// Non-fatal warnings surfaced as banners or diagnostics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WarningCode {
    LowMemory,
    HighThermal,
    SlowInference,
    ModeDegraded,
    EngineRestarted,
}

/// Compact summary of a completed/failed/cancelled task for Activity (S18).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskSummary {
    pub task_id: String,
    pub command: String,
    pub source: Source,
    pub target_app: Option<String>,
    pub started_ms: u64,
    pub duration_ms: u64,
    pub step_count: u32,
    pub outcome: Outcome,
    pub summary: String,
    pub failure: Option<ErrorCode>,
}

/// One-shot events emitted via `EngineListener::on_event`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum EngineEvent {
    ConfirmationRequested(ConfirmationView),
    ConfirmationResolved {
        request_id: u64,
        approved: bool,
        timed_out: bool,
    },
    Spoke(String),
    /// What the speech model transcribed from the user, wake phrase or not (live caption).
    Heard(String),
    ModelStatusChanged(ModelStatus),
    ModeChanged(OperatingMode),
    TaskFinished(TaskSummary),
    Warning(WarningCode),
    EngineError(ErrorCode),
}
