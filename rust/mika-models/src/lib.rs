#![forbid(unsafe_code)]
//! Model traits, mock backend, and model manager for Mika.

pub mod heuristic_judge;
pub mod manager;
pub mod mock;
pub mod traits;
pub mod types;

pub use heuristic_judge::HeuristicJudgeModel;
pub use manager::{compute_sha256, ManifestEntry, ModelManager, ModelManifest};

pub use traits::{JudgeModel, ModelBackend, SpeechModel, ToolModel, VisionModel};
pub use types::{
    BackendAvailability, ChecksumStatus, HistoryEntry, ImageFormat, JudgeCandidate, JudgeRequest,
    ModelError, ModelId, ModelState, ModelStats, ModelStatus, PlanRequest, Screenshot, SpeechEvent,
    VisionBox, VisionContext, VisionObject, VisionRelation, VisionText,
};
