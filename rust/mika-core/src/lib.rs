#![forbid(unsafe_code)]
//! Mika cognitive core: orchestrator, router, policy, traces, macros, metrics.

pub mod config;
pub mod error;
pub mod events;
pub mod macros;
pub mod metrics;
pub mod orchestrator;
pub mod policy;
pub mod router;
pub mod state;
pub mod trace;

pub use config::{BackendPref, ConfigApplyResult, ConfirmPrefs, EngineConfig, VisionMode};
pub use error::{ErrorCatalogEntry, ErrorCode, MikaError};
pub use events::{EngineEvent, TaskSummary, WarningCode};
pub use macros::{validate_macro, MacroDef, MacroValidation, OnFailure, ValidationIssue};
pub use metrics::{LatencyHistogram, MetricsCollector, MetricsSnapshot, StageStats};
pub use orchestrator::{Effect, Orchestrator, OrchestratorEvent};
pub use policy::{redact_text_for_trace, validate_action, Decision, PolicyContext};
pub use router::{normalize, route_command, Route};
pub use state::{
    ConfirmCategory, ConfirmationView, EngineSnapshot, EngineState, EngineStatus, OperatingMode,
    Outcome, Source, StepStatus, StepView, TaskResult, TaskView,
};
pub use trace::{TaskQuery, TraceEvent, TraceKind, TraceStore};
