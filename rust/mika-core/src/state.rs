//! Engine state model and UI-facing snapshots (`docs/04-rust-core.md` §3).

use serde::{Deserialize, Serialize};

use crate::error::ErrorCode;

/// Top-level health/lifecycle status of `MikaEngine`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EngineStatus {
    Initializing,
    Ready,
    Paused,
    Error { code: ErrorCode, message: String },
}

/// Operating mode computed by Rust based on permissions, models, and AAPM (`docs/11`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OperatingMode {
    Full,
    Deterministic,
    VoiceOnly,
}

/// 13 distinct orchestrator states rendered by S12–S17.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EngineState {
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

impl EngineState {
    pub const ALL: &'static [EngineState] = &[
        Self::Idle,
        Self::WakeDetected,
        Self::Listening,
        Self::Transcribing,
        Self::Understanding,
        Self::Planning,
        Self::Observing,
        Self::Executing,
        Self::Verifying,
        Self::AwaitingConfirmation,
        Self::Completed,
        Self::Failed,
        Self::Cancelled,
    ];

    pub const ALL_ACTIVE: &'static [EngineState] = &[
        Self::WakeDetected,
        Self::Listening,
        Self::Transcribing,
        Self::Understanding,
        Self::Planning,
        Self::Observing,
        Self::Executing,
        Self::Verifying,
        Self::AwaitingConfirmation,
    ];

    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Cancelled)
    }

    pub fn is_active(self) -> bool {
        !matches!(self, Self::Idle) && !self.is_terminal()
    }
}

/// How a task was initiated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    Voice,
    Text,
    Macro,
    Fast,
}

/// Execution status of a single step in `TaskView`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepStatus {
    Pending,
    InProgress,
    Done,
    Failed,
    WaitingUser,
    Skipped,
}

/// Terminal outcome of a task.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Completed,
    Failed,
    Cancelled,
}

/// Sensitive action categories requiring confirmation (`docs/10`, `schemas/engine-config.schema.json`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfirmCategory {
    Send,
    Payment,
    Delete,
    Uninstall,
    Password,
    Permission,
    PublicPost,
    FinancialApp,
}

/// Single step rendered in the live execution view (S15).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepView {
    pub index: u32,
    pub title: String,
    pub status: StepStatus,
    pub detail: Option<String>,
    pub duration_ms: Option<u32>,
}

/// Result summary for a finished task (S17).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskResult {
    pub outcome: Outcome,
    pub summary: String,
    pub failure: Option<ErrorCode>,
}

/// Current or most recently finished task.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskView {
    pub task_id: String,
    pub command: String,
    pub source: Source,
    pub target_app: Option<String>,
    pub started_ms: u64,
    pub finished_ms: Option<u64>,
    pub steps: Vec<StepView>,
    /// `Some` only for macros or known deterministic plans; `None` for model-driven tasks.
    pub planned_total: Option<u32>,
    pub result: Option<TaskResult>,
}

/// Pending confirmation prompt rendered in S16 and notification.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfirmationView {
    pub request_id: u64,
    pub category: ConfirmCategory,
    pub action_text: String,
    pub target_app: String,
    pub content: Option<String>,
    pub reason: String,
    pub expires_ms: u64,
}

/// Immutable engine state snapshot observed by the UI.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EngineSnapshot {
    pub status: EngineStatus,
    pub mode: OperatingMode,
    pub state: EngineState,
    pub task: Option<TaskView>,
    pub mic_active: bool,
    /// Real RMS 0.0..=1.0 from audio input; `None` if unavailable.
    pub input_level: Option<f32>,
    pub models_loaded: u8,
    pub models_required: u8,
    pub confirmation: Option<ConfirmationView>,
    pub seq: u64,
}

impl Default for EngineSnapshot {
    fn default() -> Self {
        Self {
            status: EngineStatus::Initializing,
            mode: OperatingMode::Deterministic,
            state: EngineState::Idle,
            task: None,
            mic_active: false,
            input_level: None,
            models_loaded: 0,
            models_required: 2,
            confirmation: None,
            seq: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_and_terminal_states_partition_non_idle() {
        assert!(!EngineState::Idle.is_active());
        assert!(!EngineState::Idle.is_terminal());

        for &s in EngineState::ALL {
            if s == EngineState::Idle {
                continue;
            }
            assert_ne!(s.is_active(), s.is_terminal());
        }
    }
}
