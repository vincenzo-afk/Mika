//! Trait abstractions for all model modalities (`docs/05-model-layer.md`).

use crate::types::{
    BackendAvailability, JudgeRequest, ModelError, PlanRequest, Screenshot, SpeechEvent,
    VisionContext,
};
use mika_actions::ToolCall;

/// Wake word + speech-to-text model (`Whistle` or fallback).
pub trait SpeechModel: Send {
    fn feed(&mut self, pcm: &[i16]) -> SpeechEvent;
    fn reset(&mut self);
    fn set_sensitivity(&mut self, s: f32);
}

/// Vision-to-JSON model (`Mirage` or OCR fallback).
pub trait VisionModel: Send {
    fn analyze(&mut self, shot: &Screenshot) -> Result<VisionContext, ModelError>;
}

/// Tool-calling planner model (`Needle 3` or fallback).
pub trait ToolModel: Send {
    fn plan(&mut self, req: &PlanRequest) -> Result<ToolCall, ModelError>;
}

/// Candidate-ranking judge model (`Laya` or heuristic fallback).
pub trait JudgeModel: Send {
    fn rank(&mut self, req: &JudgeRequest) -> Result<Vec<(u16, f32)>, ModelError>;
}

/// Metadata & availability reporting for any model backend.
pub trait ModelBackend {
    fn id(&self) -> &'static str;
    fn available(&self) -> BackendAvailability;
}
