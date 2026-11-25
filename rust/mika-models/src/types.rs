//! Model status, request/response contracts, and error types.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Canonical model identifiers in Mika.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ModelId {
    Whistle,
    #[serde(rename = "needle-3")]
    Needle3,
    Mirage,
    Laya,
}

impl ModelId {
    pub const ALL: &'static [ModelId] = &[Self::Whistle, Self::Needle3, Self::Mirage, Self::Laya];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Whistle => "whistle",
            Self::Needle3 => "needle-3",
            Self::Mirage => "mirage",
            Self::Laya => "laya",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Whistle => "Whistle",
            Self::Needle3 => "Needle 3",
            Self::Mirage => "Mirage",
            Self::Laya => "Laya",
        }
    }

    pub fn purpose(self) -> &'static str {
        match self {
            Self::Whistle => "Wake word & offline speech-to-text",
            Self::Needle3 => "On-device tool-call planner",
            Self::Mirage => "Screen vision & OCR fallback",
            Self::Laya => "Optional candidate-ranking judge",
        }
    }

    pub fn is_required(self) -> bool {
        matches!(self, Self::Whistle | Self::Needle3)
    }
}

impl std::fmt::Display for ModelId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Lifecycle state of a model in `ModelManager`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModelState {
    Missing,
    Imported,
    Verifying,
    Verified,
    Loading,
    Loaded,
    Error,
}

/// SHA-256 verification status against `models/manifest.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChecksumStatus {
    Unknown,
    Ok,
    Mismatch,
}

/// Availability of the inference backend for a model.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackendAvailability {
    Available,
    Unavailable(String),
}

/// Measured inference latency statistics (never fabricated; `None` if no calls yet).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelStats {
    pub p50_ms: Option<u32>,
    pub p95_ms: Option<u32>,
    pub calls: u64,
}

/// Full status snapshot for a single model (powers S20-S22).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelStatus {
    pub id: ModelId,
    pub display_name: String,
    pub purpose: String,
    pub required: bool,
    pub state: ModelState,
    pub version: Option<String>,
    pub size_bytes: Option<u64>,
    pub sha256_expected: Option<String>,
    pub checksum: ChecksumStatus,
    pub backend: Option<String>,
    pub backend_available: BackendAvailability,
    pub last_loaded_ms: Option<u64>,
    pub memory_bytes: Option<u64>,
    pub stats: Option<ModelStats>,
    pub error_code: Option<u32>,
}

/// Events emitted by `SpeechModel::feed`.
#[derive(Clone, Debug, PartialEq)]
pub enum SpeechEvent {
    WakeWord,
    Partial(String),
    Final(String),
    Silence,
    Level(f32),
}

/// Image encoding for screenshots passed to `VisionModel`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageFormat {
    Png,
    Rgba8888,
}

/// Screenshot payload passed to `VisionModel::analyze`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screenshot {
    pub width: u32,
    pub height: u32,
    pub format: ImageFormat,
    pub bytes: Vec<u8>,
}

/// Normalized bounding box in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisionBox {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VisionText {
    pub text: String,
    pub box_px: VisionBox,
    pub conf: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VisionObject {
    pub label: String,
    pub box_px: VisionBox,
    pub conf: f32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisionRelation {
    pub a: String,
    pub rel: String,
    pub b: String,
}

/// Structured output from `VisionModel::analyze` (Mirage).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VisionContext {
    pub width: u32,
    pub height: u32,
    pub texts: Vec<VisionText>,
    pub objects: Vec<VisionObject>,
    pub relations: Vec<VisionRelation>,
}

/// Single previous step summary included in `PlanRequest::history`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub action: String,
    pub args: String,
    pub result: String,
}

/// Request passed to `ToolModel::plan` (Needle 3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlanRequest {
    pub goal: String,
    pub screen: String,
    pub vision: Option<VisionContext>,
    pub history: Vec<HistoryEntry>,
    pub tools_json: String,
}

/// Candidate UI element for `JudgeModel::rank` (Laya).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JudgeCandidate {
    pub id: u16,
    pub label: String,
    pub context: String,
}

/// Request passed to `JudgeModel::rank`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JudgeRequest {
    pub goal: String,
    pub candidates: Vec<JudgeCandidate>,
}

/// Errors produced by model backends.
#[derive(Debug, Error)]
pub enum ModelError {
    #[error("model missing: {0}")]
    Missing(ModelId),
    #[error("model checksum mismatch")]
    ChecksumMismatch,
    #[error("model load failed: {0}")]
    LoadFailed(String),
    #[error("backend unavailable: {0}")]
    BackendUnavailable(String),
    #[error("inference failed: {0}")]
    InferFailed(String),
    #[error("plan parse error: {0}")]
    ParseError(String),
    #[error("model inference timed out")]
    Timeout,
}
