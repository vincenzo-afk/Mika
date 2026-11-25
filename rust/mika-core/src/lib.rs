#![forbid(unsafe_code)]
//! Mika cognitive core: orchestrator, router, policy, traces, macros, metrics.

pub mod config;
pub mod error;
pub mod events;
pub mod state;

pub use config::{BackendPref, ConfigApplyResult, ConfirmPrefs, EngineConfig, VisionMode};
pub use error::{ErrorCatalogEntry, ErrorCode, MikaError};
pub use events::{EngineEvent, TaskSummary, WarningCode};
pub use state::{
    ConfirmCategory, ConfirmationView, EngineSnapshot, EngineState, EngineStatus, OperatingMode,
    Outcome, Source, StepStatus, StepView, TaskResult, TaskView,
};
