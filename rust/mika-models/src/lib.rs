#![forbid(unsafe_code)]
//! Model traits, mock backend, and model manager for Mika.

pub mod mock;
pub mod traits;
pub mod types;

pub use traits::{JudgeModel, ModelBackend, SpeechModel, ToolModel, VisionModel};
pub use types::{
    BackendAvailability, ChecksumStatus, HistoryEntry, ImageFormat, JudgeCandidate, JudgeRequest,
    ModelError, ModelId, ModelState, ModelStats, ModelStatus, PlanRequest, Screenshot, SpeechEvent,
    VisionBox, VisionContext, VisionObject, VisionRelation, VisionText,
};
