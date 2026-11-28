//! Active on-device fallback implementations for Whistle, Mirage, and Needle 3
//! so all four model roles (`SpeechModel`, `VisionModel`, `ToolModel`, `JudgeModel`)
//! operate and coordinate even when external Cactus weights are not yet imported.

use crate::heuristic_judge::HeuristicJudgeModel;
use crate::traits::{JudgeModel, SpeechModel, ToolModel, VisionModel};
use crate::types::{
    JudgeCandidate, JudgeRequest, ModelError, PlanRequest, Screenshot, SpeechEvent, VisionContext,
};
use mika_actions::{Action, Direction, ToolCall};

/// Real-time energy VAD & input-level meter (`Whistle` baseline).
pub struct LocalSpeechModel {
    sensitivity: f32,
    speaking: bool,
    silent_frames: u32,
}

impl Default for LocalSpeechModel {
    fn default() -> Self {
        Self::new(0.5)
    }
}

impl LocalSpeechModel {
    pub fn new(sensitivity: f32) -> Self {
        Self {
            sensitivity: sensitivity.clamp(0.05, 0.95),
            speaking: false,
            silent_frames: 0,
        }
    }
}

impl SpeechModel for LocalSpeechModel {
    fn feed(&mut self, pcm: &[i16]) -> SpeechEvent {
        if pcm.is_empty() {
            return SpeechEvent::Silence;
        }
        let sum_sq: f64 = pcm.iter().map(|&s| (s as f64) * (s as f64)).sum();
        let rms = (sum_sq / pcm.len() as f64).sqrt() / 32768.0;
        let level = (rms as f32 * 4.0).clamp(0.0, 1.0);
        let threshold = 0.04 * (1.2 - self.sensitivity);

        if level > threshold {
            self.silent_frames = 0;
            if !self.speaking {
                self.speaking = true;
            }
        } else if self.speaking {
            self.silent_frames += 1;
            if self.silent_frames > 25 {
                self.speaking = false;
                self.silent_frames = 0;
                return SpeechEvent::Silence;
            }
        }
        SpeechEvent::Level(level)
    }

    fn reset(&mut self) {
        self.speaking = false;
        self.silent_frames = 0;
    }

    fn set_sensitivity(&mut self, s: f32) {
        self.sensitivity = s.clamp(0.05, 0.95);
    }
}

/// On-device screenshot analyzer (`Mirage` baseline): extracts PNG dimensions
/// and prepares `VisionContext` for Needle 3 + Laya coordination.
#[derive(Default)]
pub struct LocalVisionModel;

impl VisionModel for LocalVisionModel {
    fn analyze(&mut self, shot: &Screenshot) -> Result<VisionContext, ModelError> {
        let (w, h) = parse_png_dimensions(&shot.bytes).unwrap_or((shot.width, shot.height));
        Ok(VisionContext {
            width: w,
            height: h,
            texts: Vec::new(),
            objects: Vec::new(),
            relations: Vec::new(),
        })
    }
}

fn parse_png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    // PNG signature (8) + IHDR length (4) + "IHDR" (4) + width (4) + height (4)
    if bytes.len() < 24 || &bytes[0..8] != b"\x89PNG\r\n\x1a\n" || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    Some((w, h))
}

#[derive(Debug, Clone)]
pub(crate) struct ParsedNode {
    pub(crate) id: u16,
    pub(crate) role: String,
    pub(crate) label: String,
    pub(crate) scrollable: bool,
    pub(crate) focused: bool,
}

/// On-device multi-step planner (`Needle 3` baseline) that parses `PrunedScreen` +
/// `VisionContext`, decomposes compound commands, and coordinates with `HeuristicJudgeModel`.
#[derive(Default)]
pub struct LocalToolModel {
    judge: HeuristicJudgeModel,
}

impl ToolModel for LocalToolModel {
    fn plan(&mut self, req: &PlanRequest) -> Result<ToolCall, ModelError> {
        let clauses = split_clauses(&req.goal);
        if clauses.is_empty() {
            return Ok(ToolCall::new(Action::Done {
                summary: "Completed.".into(),
            }));
        }

        let step_idx = req.history.len();
        if step_idx >= clauses.len() {
            return Ok(ToolCall::new(Action::Done {
                summary: format!("Completed: {}", req.goal),
            }));
        }

        let clause = clauses[step_idx].trim();
        let lower = clause.to_lowercase();
        let nodes = parse_prompt_screen(&req.screen);

        // 1. Open app
        if let Some(app) = lower.strip_prefix("open ") {
            let app_name = app.trim();
            if !app_name.is_empty() && !matches!(app_name, "notifications" | "quick settings") {
                return Ok(ToolCall {
                    action: Action::OpenApp {
                        name: Some(app_name.to_string()),
                        package: None,
                    },
                    confidence: 0.95,
                    reason: Some(format!("Open app '{app_name}'")),
                });
            }
        }

        // 2. Navigation globals
        if lower == "back" || lower == "go back" {
            return Ok(ToolCall::new(Action::Back));
        }
        if lower == "home" || lower == "go home" {
            return Ok(ToolCall::new(Action::Home));
        }
        if matches!(lower.as_str(), "open notifications" | "notifications") {
            return Ok(ToolCall::new(Action::OpenNotifications));
        }
        if matches!(lower.as_str(), "open quick settings" | "quick settings") {
            return Ok(ToolCall::new(Action::OpenQuickSettings));
        }
        if lower == "recents" || lower == "recent apps" {
            return Ok(ToolCall::new(Action::Recents));
        }
        if lower.contains("scroll down") || lower == "swipe up" {
            return Ok(ToolCall::new(Action::Scroll {
                direction: Direction::Down,
                id: None,
            }));
        }
        if lower.contains("scroll up") || lower == "swipe down" {
            return Ok(ToolCall::new(Action::Scroll {
                direction: Direction::Up,
                id: None,
            }));
        }

        // 3. Type text
        for prefix in ["type ", "enter ", "write "] {
            if let Some(rest) = lower.strip_prefix(prefix) {
                let text = clause[prefix.len()..].trim().to_string();
                if !rest.is_empty() {
                    let target_id = nodes
                        .iter()
                        .find(|n| n.role == "input" && n.focused)
                        .or_else(|| nodes.iter().find(|n| n.role == "input"))
                        .map(|n| n.id);
                    return Ok(ToolCall {
                        action: Action::TypeText {
                            id: target_id,
                            text,
                            submit: true,
                        },
                        confidence: 0.9,
                        reason: Some("Type text into input field".into()),
                    });
                }
            }
        }

        // 4. Tap element via JudgeModel ranking over PrunedScreen nodes
        let target_query = strip_action_verb(clause);
        let candidates: Vec<JudgeCandidate> = nodes
            .iter()
            .filter(|n| !n.label.is_empty())
            .map(|n| JudgeCandidate {
                id: n.id,
                label: n.label.clone(),
                context: n.role.clone(),
            })
            .collect();

        if !candidates.is_empty() {
            let ranked = self.judge.rank(&JudgeRequest {
                goal: target_query.to_string(),
                candidates,
            })?;
            if let Some(&(best_id, score)) = ranked.first() {
                if score >= 0.25 {
                    return Ok(ToolCall {
                        action: Action::TapElement {
                            id: Some(best_id),
                            text: None,
                        },
                        confidence: score.clamp(0.4, 0.95),
                        reason: Some(format!(
                            "Matched UI element [{best_id}] for '{target_query}'"
                        )),
                    });
                }
            }
        }

        // 5. Vision OCR fallback if Mirage detected matching text on screen
        if let Some(ref vision) = req.vision {
            let q = target_query.to_lowercase();
            if let Some(vt) = vision
                .texts
                .iter()
                .find(|t| t.text.to_lowercase().contains(&q))
            {
                let cx = (vt.box_px.left + vt.box_px.right) / 2;
                let cy = (vt.box_px.top + vt.box_px.bottom) / 2;
                return Ok(ToolCall {
                    action: Action::TapXy { x: cx, y: cy },
                    confidence: 0.7,
                    reason: Some(format!("Tap Vision OCR text '{}'", vt.text)),
                });
            }
        }

        // 6. Scroll if scrollable container exists and we haven't exhausted attempts
        if nodes.iter().any(|n| n.scrollable) && step_idx < 3 {
            return Ok(ToolCall {
                action: Action::Scroll {
                    direction: Direction::Down,
                    id: None,
                },
                confidence: 0.5,
                reason: Some(format!("Scroll to find '{target_query}'")),
            });
        }

        // Nothing on screen matches this step: say so rather than claim success.
        Ok(ToolCall::new(Action::Fail {
            reason: format!("Couldn't find '{target_query}' on the screen"),
        }))
    }
}

pub(crate) fn split_clauses(goal: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    for seg in goal.split(" then ") {
        for sub in seg.split(" and ") {
            let trimmed = sub.trim();
            if !trimmed.is_empty() {
                parts.push(trimmed);
            }
        }
    }
    parts
}

fn strip_action_verb(clause: &str) -> &str {
    let lower = clause.to_lowercase();
    for prefix in [
        "tap on ",
        "tap ",
        "click on ",
        "click ",
        "press ",
        "select ",
        "open ",
        "go to ",
    ] {
        if lower.starts_with(prefix) && clause.len() > prefix.len() {
            return clause[prefix.len()..].trim();
        }
    }
    clause.trim()
}

pub(crate) fn parse_prompt_screen(screen: &str) -> Vec<ParsedNode> {
    let mut out = Vec::new();
    for line in screen.lines() {
        let line = line.trim();
        if !line.starts_with('[') {
            continue;
        }
        let Some(end_bracket) = line.find(']') else {
            continue;
        };
        let Ok(id) = line[1..end_bracket].parse::<u16>() else {
            continue;
        };
        let rest = line[end_bracket + 1..].trim();
        let mut role_end = rest.find(' ').unwrap_or(rest.len());
        let role = rest[..role_end].to_string();
        let after_role = rest[role_end..].trim();

        let label = if let Some(start_q) = after_role.find('"') {
            let after_q = &after_role[start_q + 1..];
            if let Some(end_q) = after_q.find('"') {
                after_q[..end_q].replace("\\\"", "\"")
            } else {
                String::new()
            }
        } else {
            role_end = rest.find(' ').unwrap_or(rest.len());
            let _ = role_end;
            String::new()
        };

        out.push(ParsedNode {
            id,
            role,
            label,
            scrollable: line.contains(" scrollable"),
            focused: line.contains(" focused"),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{HistoryEntry, ImageFormat};

    #[test]
    fn local_tool_model_plans_compound_goal() {
        let mut tool = LocalToolModel::default();
        let screen = "app=com.android.settings screen=1080x2400\n[1] text \"Settings\"\n[2] button \"Battery\" (0,400,1080,550) enabled\n[3] button \"Display\" (0,560,1080,710) enabled\n";

        let step1 = tool
            .plan(&PlanRequest {
                goal: "open settings and tap battery".into(),
                screen: screen.into(),
                vision: None,
                history: vec![],
                tools_json: "[]".into(),
            })
            .unwrap();
        assert_eq!(
            step1.action,
            Action::OpenApp {
                name: Some("settings".into()),
                package: None
            }
        );

        let step2 = tool
            .plan(&PlanRequest {
                goal: "open settings and tap battery".into(),
                screen: screen.into(),
                vision: None,
                history: vec![HistoryEntry {
                    action: "Open Settings".into(),
                    args: String::new(),
                    result: "Done".into(),
                }],
                tools_json: "[]".into(),
            })
            .unwrap();
        assert_eq!(
            step2.action,
            Action::TapElement {
                id: Some(2),
                text: None
            }
        );
    }

    #[test]
    fn local_vision_parses_png_ihdr() {
        let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        bytes.extend_from_slice(&13u32.to_be_bytes());
        bytes.extend_from_slice(b"IHDR");
        bytes.extend_from_slice(&1080u32.to_be_bytes());
        bytes.extend_from_slice(&2400u32.to_be_bytes());
        bytes.extend_from_slice(&[8, 6, 0, 0, 0]);

        let mut vision = LocalVisionModel;
        let ctx = vision
            .analyze(&Screenshot {
                width: 0,
                height: 0,
                format: ImageFormat::Png,
                bytes,
            })
            .unwrap();
        assert_eq!(ctx.width, 1080);
        assert_eq!(ctx.height, 2400);
    }

    #[test]
    fn local_speech_computes_level() {
        let mut speech = LocalSpeechModel::default();
        let ev = speech.feed(&[4000i16; 320]);
        match ev {
            SpeechEvent::Level(l) => assert!(l > 0.1),
            other => panic!("expected Level, got {other:?}"),
        }
    }
}
