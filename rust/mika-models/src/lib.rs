#![forbid(unsafe_code)]
//! Model traits, mock backend, and model manager for Mika.

#[cfg(feature = "cactus")]
pub mod cactus_needle;
#[cfg(feature = "cactus")]
pub mod cactus_whistle;
pub mod heuristic_judge;
pub mod local_suite;
pub mod manager;
pub mod mock;
pub mod traits;
pub mod types;

#[cfg(feature = "cactus")]
pub use cactus_needle::CactusToolModel;
#[cfg(feature = "cactus")]
pub use cactus_whistle::CactusSpeechModel;
pub use heuristic_judge::HeuristicJudgeModel;
pub use local_suite::{LocalSpeechModel, LocalToolModel, LocalVisionModel};
pub use manager::{compute_sha256, ManifestEntry, ModelManager, ModelManifest};

pub use traits::{JudgeModel, ModelBackend, SpeechModel, ToolModel, VisionModel};
pub use types::{
    BackendAvailability, ChecksumStatus, HistoryEntry, ImageFormat, JudgeCandidate, JudgeRequest,
    ModelError, ModelId, ModelState, ModelStats, ModelStatus, PlanRequest, Screenshot, SpeechEvent,
    VisionBox, VisionContext, VisionObject, VisionRelation, VisionText,
};
