//! Needle 3 tool-calling backend over `cactus-rs` (`docs/05-model-layer.md`).
//!
//! Needle 3 is a sentence-to-call router: it is accurate on one short request against a small
//! tool set and unreliable when handed a whole screen dump (measured in T0.3, see
//! `docs/VERIFICATION_LOG.md`). So each `plan` call sends Needle only the current clause of the
//! goal, and Rust grounds the answer against the pruned screen: element text becomes an element
//! id here, never in the model. When Needle produces no usable call the heuristic
//! [`LocalToolModel`] answers, so commands that worked before keep working.

use std::path::Path;

use cactus_rs::needle::{Call, Needle, Tool, Weights};
use mika_actions::{Action, ToolCall};
use serde_json::{json, Value};

use crate::heuristic_judge::HeuristicJudgeModel;
use crate::local_suite::{parse_prompt_screen, split_clauses, LocalToolModel, ParsedNode};
use crate::traits::{JudgeModel, ToolModel};
use crate::types::{JudgeCandidate, JudgeRequest, ModelError, PlanRequest};

const SYSTEM_PROMPT: &str = "You operate an Android phone for the user. \
Call the one tool that performs the user's request.";

/// Minimum judge score for a Needle element text to count as matching a screen node.
const MATCH_THRESHOLD: f32 = 0.25;

fn no_args() -> Value {
    json!({"type": "object", "properties": {}})
}

fn tools() -> Vec<Tool> {
    vec![
        Tool::new(
            "open_app",
            "Launch an installed app by its name",
            json!({"type": "object", "properties": {"name": {"type": "string"}}, "required": ["name"]}),
        ),
        Tool::new(
            "tap_element",
            "Tap a button, item or link on the screen by its visible text",
            json!({"type": "object", "properties": {"text": {"type": "string"}}, "required": ["text"]}),
        ),
        Tool::new(
            "type_text",
            "Type text into the input field, for searching or writing a message",
            json!({"type": "object", "properties": {"text": {"type": "string"}}, "required": ["text"]}),
        ),
        Tool::new(
            "scroll",
            "Scroll the screen up, down, left or right",
            json!({"type": "object", "properties": {"direction": {"type": "string", "enum": ["up", "down", "left", "right"]}}, "required": ["direction"]}),
        ),
        Tool::new("back", "Go back to the previous screen", no_args()),
        Tool::new("home", "Go to the home screen", no_args()),
        Tool::new("recents", "Show recent apps", no_args()),
        Tool::new("open_notifications", "Open the notifications", no_args()),
        Tool::new("open_quick_settings", "Open quick settings", no_args()),
        Tool::new(
            "set_toggle",
            "Turn wifi, bluetooth, airplane mode, flashlight or do not disturb on or off",
            json!({"type": "object", "properties": {
                "setting": {"type": "string", "enum": ["wifi", "bluetooth", "airplane", "flashlight", "dnd"]},
                "on": {"type": "boolean"}
            }, "required": ["setting", "on"]}),
        ),
        Tool::new("read_screen", "Read what is on the screen aloud", no_args()),
        Tool::new(
            "web_search",
            "Search the web for information",
            json!({"type": "object", "properties": {"query": {"type": "string"}}, "required": ["query"]}),
        ),
    ]
}

/// Literal commands the heuristic planner executes exactly; Needle misreads some of them
/// (measured: "go back" -> scroll, "type cats" -> scroll).
fn is_literal_command(clause: &str) -> bool {
    matches!(
        clause,
        "back" | "go back" | "home" | "go home" | "recents" | "recent apps"
    ) || ["type ", "enter ", "write "]
        .iter()
        .any(|p| clause.starts_with(p))
}

/// [`ToolModel`] backed by Needle 3 running in the Cactus engine.
pub struct CactusToolModel {
    needle: Needle,
    judge: HeuristicJudgeModel,
    fallback: LocalToolModel,
}

impl CactusToolModel {
    /// Loads `needle3.cact` from `path`.
    pub fn load(path: &Path) -> Result<Self, ModelError> {
        let weights = Weights::from_file(path)
            .map_err(|e| ModelError::LoadFailed(format!("needle3 weights: {e}")))?;
        let needle = Needle::builder(weights)
            .system(SYSTEM_PROMPT)
            .tools(tools())
            .build()
            .map_err(|e| ModelError::LoadFailed(format!("needle3 init: {e}")))?;
        Ok(Self {
            needle,
            judge: HeuristicJudgeModel,
            fallback: LocalToolModel::default(),
        })
    }

    /// Best screen node for `text`, by the same judge the heuristic planner uses.
    fn match_node(&mut self, text: &str, nodes: &[ParsedNode]) -> Option<(u16, f32)> {
        let candidates: Vec<JudgeCandidate> = nodes
            .iter()
            .filter(|n| !n.label.is_empty())
            .map(|n| JudgeCandidate {
                id: n.id,
                label: n.label.clone(),
                context: n.role.clone(),
            })
            .collect();
        if candidates.is_empty() {
            return None;
        }
        let ranked = self
            .judge
            .rank(&JudgeRequest {
                goal: text.to_string(),
                candidates,
            })
            .ok()?;
        ranked
            .first()
            .copied()
            .filter(|&(_, s)| s >= MATCH_THRESHOLD)
    }

    /// Turns one Needle call into a screen-grounded [`ToolCall`], or `None` if it cannot be.
    fn ground(&mut self, call: &Call, nodes: &[ParsedNode], confidence: f32) -> Option<ToolCall> {
        let args = call.arguments();
        let text_arg = || args.get("text").and_then(Value::as_str).map(str::to_string);
        let action = match call.name() {
            "tap_element" => {
                let (id, score) = self.match_node(&text_arg()?, nodes)?;
                return Some(ToolCall {
                    action: Action::TapElement {
                        id: Some(id),
                        text: None,
                    },
                    confidence: confidence.min(score.clamp(0.4, 0.95)),
                    reason: None,
                });
            }
            "type_text" => {
                let id = nodes
                    .iter()
                    .find(|n| n.role == "input" && n.focused)
                    .or_else(|| nodes.iter().find(|n| n.role == "input"))
                    .map(|n| n.id);
                Action::TypeText {
                    id,
                    text: text_arg()?,
                    submit: true,
                }
            }
            name => {
                let value = json!({ "function": name, "args": args });
                serde_json::from_value::<ToolCall>(value).ok()?.action
            }
        };
        Some(ToolCall {
            action,
            confidence,
            reason: None,
        })
    }
}

impl ToolModel for CactusToolModel {
    fn plan(&mut self, req: &PlanRequest) -> Result<ToolCall, ModelError> {
        let clauses = split_clauses(&req.goal);
        let Some(clause) = clauses.get(req.history.len()) else {
            return self.fallback.plan(req);
        };
        let clause = clause.trim().to_lowercase();
        if is_literal_command(&clause) {
            return self.fallback.plan(req);
        }

        self.needle.reset();
        let completion = self
            .needle
            .complete(&clause)
            .map_err(|e| ModelError::InferFailed(e.to_string()))?;
        let nodes = parse_prompt_screen(&req.screen);

        // Calls the engine kept first, then the ones it hesitated on, at lower confidence.
        let kept = completion.calls().iter().map(|c| (c, 0.9));
        let hesitant = completion.suppressed_calls().iter().map(|c| (c, 0.6));
        let candidates: Vec<(Call, f32)> =
            kept.chain(hesitant).map(|(c, s)| (c.clone(), s)).collect();
        for (call, confidence) in &candidates {
            if let Some(mut tc) = self.ground(call, &nodes, *confidence) {
                tc.reason = Some(format!("Needle 3: {} for '{clause}'", call.name()));
                return Ok(tc);
            }
        }
        self.fallback.plan(req)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::HistoryEntry;

    fn req(goal: &str, screen: &str, done_steps: usize) -> PlanRequest {
        PlanRequest {
            goal: goal.into(),
            screen: screen.into(),
            vision: None,
            history: (0..done_steps)
                .map(|_| HistoryEntry {
                    action: "step".into(),
                    args: String::new(),
                    result: "Done".into(),
                })
                .collect(),
            tools_json: "[]".into(),
        }
    }

    /// Runs only with real weights:
    /// `MIKA_NEEDLE3=path/to/needle3.cact cargo test --features cactus -- --ignored`.
    #[test]
    #[ignore]
    fn needle_plans_against_real_weights() {
        let path = std::env::var("MIKA_NEEDLE3").expect("MIKA_NEEDLE3 set");
        let mut model = CactusToolModel::load(Path::new(&path)).expect("load");
        let settings = "app=com.android.settings screen=1080x2400\n\
            [1] button \"Network & internet\" (0,400,1080,550) enabled\n\
            [2] button \"Wi-Fi\" (0,560,1080,710) enabled\n\
            [3] button \"Bluetooth\" (0,720,1080,870) enabled\n";
        let search = "[4] input \"Search\" (0,100,1080,200) enabled focused\n";

        let mut plan = |r: PlanRequest| model.plan(&r).expect("plan").action;
        assert!(
            matches!(plan(req("open youtube", "", 0)), Action::OpenApp { name: Some(n), .. } if n.eq_ignore_ascii_case("youtube"))
        );
        assert!(matches!(plan(req("go back", "", 0)), Action::Back));
        assert!(matches!(
            plan(req("tap wi-fi", settings, 0)),
            Action::TapElement { id: Some(2), .. }
        ));
        assert!(matches!(
            plan(req("turn on the flashlight", "", 0)),
            Action::SetToggle { on: Some(true), .. }
        ));
        assert!(matches!(
            plan(req("scroll down", settings, 0)),
            Action::Scroll { .. }
        ));
        assert!(matches!(
            plan(req("open youtube and type cats", search, 1)),
            Action::TypeText { id: Some(4), .. }
        ));
    }
}
