//! Scripted, deterministic mock backends for PC tests and debug scenarios.

use std::collections::VecDeque;

use crate::traits::{JudgeModel, ModelBackend, SpeechModel, ToolModel, VisionModel};
use crate::types::{
    BackendAvailability, JudgeRequest, ModelError, PlanRequest, Screenshot, SpeechEvent,
    VisionContext,
};
use mika_actions::ToolCall;

/// Scripted `SpeechModel` returning a pre-configured sequence of `SpeechEvent`s.
#[derive(Debug, Default)]
pub struct MockSpeechModel {
    events: VecDeque<SpeechEvent>,
    sensitivity: f32,
}

impl MockSpeechModel {
    pub fn new(events: impl IntoIterator<Item = SpeechEvent>) -> Self {
        Self {
            events: events.into_iter().collect(),
            sensitivity: 0.5,
        }
    }

    pub fn sensitivity(&self) -> f32 {
        self.sensitivity
    }
}

impl SpeechModel for MockSpeechModel {
    fn feed(&mut self, _pcm: &[i16]) -> SpeechEvent {
        self.events.pop_front().unwrap_or(SpeechEvent::Silence)
    }

    fn reset(&mut self) {
        self.events.clear();
    }

    fn set_sensitivity(&mut self, s: f32) {
        self.sensitivity = s.clamp(0.0, 1.0);
    }
}

impl ModelBackend for MockSpeechModel {
    fn id(&self) -> &'static str {
        "mock-speech"
    }

    fn available(&self) -> BackendAvailability {
        BackendAvailability::Available
    }
}

/// Scripted `VisionModel` returning a queue of results.
#[derive(Debug, Default)]
pub struct MockVisionModel {
    responses: VecDeque<Result<VisionContext, ModelError>>,
}

impl MockVisionModel {
    pub fn new(responses: impl IntoIterator<Item = Result<VisionContext, ModelError>>) -> Self {
        Self {
            responses: responses.into_iter().collect(),
        }
    }
}

impl VisionModel for MockVisionModel {
    fn analyze(&mut self, shot: &Screenshot) -> Result<VisionContext, ModelError> {
        self.responses.pop_front().unwrap_or_else(|| {
            Ok(VisionContext {
                width: shot.width,
                height: shot.height,
                texts: Vec::new(),
                objects: Vec::new(),
                relations: Vec::new(),
            })
        })
    }
}

impl ModelBackend for MockVisionModel {
    fn id(&self) -> &'static str {
        "mock-vision"
    }

    fn available(&self) -> BackendAvailability {
        BackendAvailability::Available
    }
}

/// Scripted `ToolModel` returning deterministic `ToolCall`s or errors.
#[derive(Debug, Default)]
pub struct MockToolModel {
    responses: VecDeque<Result<ToolCall, ModelError>>,
    recorded_requests: Vec<PlanRequest>,
}

impl MockToolModel {
    pub fn new(responses: impl IntoIterator<Item = Result<ToolCall, ModelError>>) -> Self {
        Self {
            responses: responses.into_iter().collect(),
            recorded_requests: Vec::new(),
        }
    }

    pub fn recorded_requests(&self) -> &[PlanRequest] {
        &self.recorded_requests
    }
}

impl ToolModel for MockToolModel {
    fn plan(&mut self, req: &PlanRequest) -> Result<ToolCall, ModelError> {
        self.recorded_requests.push(req.clone());
        self.responses
            .pop_front()
            .unwrap_or_else(|| Err(ModelError::InferFailed("mock queue exhausted".into())))
    }
}

impl ModelBackend for MockToolModel {
    fn id(&self) -> &'static str {
        "mock-tool"
    }

    fn available(&self) -> BackendAvailability {
        BackendAvailability::Available
    }
}

/// Scripted `JudgeModel` scoring candidates deterministically.
#[derive(Debug, Default)]
pub struct MockJudgeModel {
    responses: VecDeque<Result<Vec<(u16, f32)>, ModelError>>,
}

impl MockJudgeModel {
    pub fn new(responses: impl IntoIterator<Item = Result<Vec<(u16, f32)>, ModelError>>) -> Self {
        Self {
            responses: responses.into_iter().collect(),
        }
    }
}

impl JudgeModel for MockJudgeModel {
    fn rank(&mut self, req: &JudgeRequest) -> Result<Vec<(u16, f32)>, ModelError> {
        if let Some(res) = self.responses.pop_front() {
            return res;
        }
        // Simple deterministic fallback: uniform decreasing scores by order.
        let n = req.candidates.len().max(1) as f32;
        Ok(req
            .candidates
            .iter()
            .enumerate()
            .map(|(idx, c)| (c.id, 1.0 - (idx as f32 / n)))
            .collect())
    }
}

impl ModelBackend for MockJudgeModel {
    fn id(&self) -> &'static str {
        "mock-judge"
    }

    fn available(&self) -> BackendAvailability {
        BackendAvailability::Available
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::ImageFormat;
    use mika_actions::Action;

    #[test]
    fn mock_speech_emits_scripted_sequence() {
        let mut speech = MockSpeechModel::new([
            SpeechEvent::WakeWord,
            SpeechEvent::Partial("open".into()),
            SpeechEvent::Final("open settings".into()),
        ]);
        assert_eq!(speech.feed(&[0; 320]), SpeechEvent::WakeWord);
        assert_eq!(speech.feed(&[0; 320]), SpeechEvent::Partial("open".into()));
        assert_eq!(
            speech.feed(&[0; 320]),
            SpeechEvent::Final("open settings".into())
        );
        assert_eq!(speech.feed(&[0; 320]), SpeechEvent::Silence);
    }

    #[test]
    fn mock_tool_records_requests_and_returns_plan() {
        let expected = ToolCall::new(Action::Back);
        let mut tool = MockToolModel::new([Ok(expected.clone())]);
        let req = PlanRequest {
            goal: "go back".into(),
            screen: "[1] btn \"Back\"".into(),
            vision: None,
            history: vec![],
            tools_json: "{}".into(),
        };
        let got = tool.plan(&req).unwrap();
        assert_eq!(got, expected);
        assert_eq!(tool.recorded_requests().len(), 1);
        assert!(tool.plan(&req).is_err());
    }

    #[test]
    fn mock_vision_returns_default_context() {
        let mut vision = MockVisionModel::default();
        let shot = Screenshot {
            width: 1080,
            height: 2400,
            format: ImageFormat::Png,
            bytes: vec![1, 2, 3],
        };
        let ctx = vision.analyze(&shot).unwrap();
        assert_eq!(ctx.width, 1080);
        assert_eq!(ctx.height, 2400);
    }
}
