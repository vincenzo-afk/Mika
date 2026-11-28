//! Pure orchestrator state machine (`docs/04-rust-core.md` §4–5).

use std::collections::HashSet;

use mika_actions::{Action, ActionResult, ResolvedNode, ToolCall};
use mika_models::VisionContext;
use mika_pruner::PrunedScreen;

use crate::config::EngineConfig;
use crate::error::ErrorCode;
use crate::events::EngineEvent;
use crate::policy::{validate_action, Decision, PolicyContext};
use crate::router::{route_command, Route};
use crate::state::{
    ConfirmCategory, ConfirmationView, EngineState, Outcome, Source, StepStatus, StepView,
    TaskResult, TaskView,
};
use crate::trace::TraceKind;

/// Inputs to the pure `Orchestrator::step` transition function.
#[derive(Clone, Debug, PartialEq)]
pub enum OrchestratorEvent {
    Wake,
    MicStart,
    TextCommand(String),
    Transcript(String),
    Screen(PrunedScreen),
    Vision(VisionContext),
    Plan(ToolCall),
    PlanFailed(ErrorCode),
    Confirmation { request_id: u64, approved: bool },
    ConfirmationTimeout,
    ActionDone(ActionResult),
    StepTimeout,
    TaskTimeout,
    ResultHoldElapsed,
    Cancel,
    Fatal(ErrorCode, String),
}

/// Side-effects emitted by `Orchestrator::step` for the runtime to execute.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    StartListening,
    CaptureUi,
    CaptureShot,
    RunVision,
    RunNeedle,
    Perform {
        action: Action,
        resolved: Option<ResolvedNode>,
    },
    Speak(String),
    EmitEvent(EngineEvent),
    Trace(TraceKind, serde_json::Value),
    Finish(TaskResult),
}

/// Reads a spoken confirmation answer: `Some(true)` for a clear yes, `Some(false)` for a clear
/// no, `None` when it is neither or both.
pub fn parse_yes_no(answer: &str) -> Option<bool> {
    const YES: &[&str] = &[
        "yes",
        "yeah",
        "yep",
        "yup",
        "sure",
        "ok",
        "okay",
        "confirm",
        "confirmed",
        "approve",
        "proceed",
        "continue",
        "go ahead",
        "do it",
        "send it",
    ];
    const NO: &[&str] = &[
        "no",
        "nope",
        "nah",
        "cancel",
        "stop",
        "don't",
        "dont",
        "do not",
        "deny",
        "abort",
        "never mind",
        "nevermind",
    ];
    let norm: String = answer
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '\'' {
                c
            } else {
                ' '
            }
        })
        .collect();
    let padded = format!(
        " {} ",
        norm.split_whitespace().collect::<Vec<_>>().join(" ")
    );
    let has = |words: &[&str]| words.iter().any(|w| padded.contains(&format!(" {w} ")));
    match (has(YES), has(NO)) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}

/// Pure, deterministic orchestrator state machine.
#[derive(Clone, Debug)]
pub struct Orchestrator {
    cfg: EngineConfig,
    state: EngineState,
    task: Option<TaskView>,
    current_screen: Option<PrunedScreen>,
    last_vision: Option<VisionContext>,
    pending_action: Option<(Action, Option<ResolvedNode>)>,
    confirmation: Option<ConfirmationView>,
    next_task_seq: u64,
    /// What the planner works towards: the router's normalized or rewritten goal, which can
    /// differ from the words the user said ("close all apps" -> "recents then tap clear all").
    goal: Option<String>,
    /// The action just performed already answered out loud (time, date, battery), so the task
    /// summary is shown but not spoken over it.
    answered_aloud: bool,
    next_confirm_id: u64,
    retries_for_step: u32,
    seen_screen_actions: HashSet<(u64, &'static str)>,
    verifying_after_action: bool,
    awaiting_dictation: bool,
    dictated_text: Option<String>,
    now_ms: u64,
}

impl Orchestrator {
    pub fn new(cfg: EngineConfig) -> Self {
        Self {
            cfg,
            state: EngineState::Idle,
            task: None,
            current_screen: None,
            last_vision: None,
            pending_action: None,
            confirmation: None,
            next_task_seq: 1,
            goal: None,
            answered_aloud: false,
            next_confirm_id: 1,
            retries_for_step: 0,
            seen_screen_actions: HashSet::new(),
            verifying_after_action: false,
            awaiting_dictation: false,
            dictated_text: None,
            now_ms: 0,
        }
    }

    /// Test helper constructing an orchestrator positioned in a given `EngineState`.
    pub fn for_test_in_state(state: EngineState) -> Self {
        let mut o = Self::new(EngineConfig::default());
        o.state = state;
        if state.is_active() {
            o.task = Some(TaskView {
                task_id: "test-task".into(),
                command: "test".into(),
                source: Source::Text,
                target_app: None,
                started_ms: 0,
                finished_ms: None,
                steps: Vec::new(),
                planned_total: None,
                result: None,
            });
        }
        if state == EngineState::AwaitingConfirmation {
            o.confirmation = Some(ConfirmationView {
                request_id: 1,
                category: ConfirmCategory::Send,
                action_text: "Tap \"Send\"".into(),
                target_app: "com.example.chat".into(),
                content: None,
                reason: "Confirmation required".into(),
                expires_ms: 30_000,
            });
        }
        o
    }

    pub fn state(&self) -> EngineState {
        self.state
    }

    /// The planner's goal for the current task, when the router supplied one.
    pub fn goal(&self) -> Option<&str> {
        self.goal.as_deref()
    }

    pub fn task(&self) -> Option<&TaskView> {
        self.task.as_ref()
    }

    pub fn current_screen(&self) -> Option<&PrunedScreen> {
        self.current_screen.as_ref()
    }

    pub fn last_vision(&self) -> Option<&VisionContext> {
        self.last_vision.as_ref()
    }

    pub fn confirmation(&self) -> Option<&ConfirmationView> {
        self.confirmation.as_ref()
    }

    pub fn dictated_text(&self) -> Option<&str> {
        self.dictated_text.as_deref()
    }

    pub fn set_now_ms(&mut self, now_ms: u64) {
        self.now_ms = now_ms;
    }

    /// Advances the state machine by one event, returning all effects to run.
    pub fn step(&mut self, ev: OrchestratorEvent) -> Vec<Effect> {
        let mut fx = Vec::new();

        // Global cancel from any active state.
        if matches!(ev, OrchestratorEvent::Cancel) {
            if self.state.is_active() {
                self.finish_task(
                    EngineState::Cancelled,
                    Outcome::Cancelled,
                    "Stopped.",
                    Some(ErrorCode::Cancelled),
                    &mut fx,
                );
            }
            return fx;
        }

        // Global fatal or task timeout from any active state.
        match &ev {
            OrchestratorEvent::TaskTimeout if self.state.is_active() => {
                self.finish_task(
                    EngineState::Failed,
                    Outcome::Failed,
                    "The task took too long.",
                    Some(ErrorCode::TaskTimeout),
                    &mut fx,
                );
                return fx;
            }
            OrchestratorEvent::Fatal(code, msg) if self.state.is_active() => {
                self.finish_task(
                    EngineState::Failed,
                    Outcome::Failed,
                    msg,
                    Some(*code),
                    &mut fx,
                );
                return fx;
            }
            _ => {}
        }

        match (self.state, ev) {
            (
                EngineState::Idle
                | EngineState::Completed
                | EngineState::Failed
                | EngineState::Cancelled,
                OrchestratorEvent::Wake,
            ) => {
                self.state = EngineState::WakeDetected;
                fx.push(Effect::StartListening);
            }
            (
                EngineState::Idle
                | EngineState::Completed
                | EngineState::Failed
                | EngineState::Cancelled,
                OrchestratorEvent::MicStart,
            ) => {
                self.state = EngineState::Listening;
                fx.push(Effect::StartListening);
            }
            (EngineState::WakeDetected, OrchestratorEvent::MicStart) => {
                self.state = EngineState::Listening;
            }
            (
                EngineState::Idle
                | EngineState::Completed
                | EngineState::Failed
                | EngineState::Cancelled
                | EngineState::Listening
                | EngineState::WakeDetected,
                OrchestratorEvent::TextCommand(cmd),
            ) => {
                self.start_task(&cmd, Source::Text, &mut fx);
                self.route_and_dispatch(&cmd, &mut fx);
            }
            (
                EngineState::WakeDetected | EngineState::Listening | EngineState::Transcribing,
                OrchestratorEvent::Transcript(cmd),
            ) => {
                if self.awaiting_dictation {
                    self.awaiting_dictation = false;
                    self.dictated_text = Some(cmd);
                    self.mark_last_step(StepStatus::Done);
                    self.state = EngineState::Planning;
                    fx.push(Effect::RunNeedle);
                } else {
                    self.start_task(&cmd, Source::Voice, &mut fx);
                    self.route_and_dispatch(&cmd, &mut fx);
                }
            }
            (EngineState::Observing, OrchestratorEvent::Screen(screen)) => {
                self.current_screen = Some(screen.clone());
                fx.push(Effect::Trace(
                    TraceKind::ScreenObserved,
                    serde_json::json!({
                        "package": screen.package,
                        "nodes": screen.nodes.len(),
                        "hash": screen.screen_hash,
                    }),
                ));
                if self.verifying_after_action {
                    self.verifying_after_action = false;
                }
                let interactive_count = screen
                    .nodes
                    .iter()
                    .filter(|n| n.flags.is_interactive())
                    .count();
                let needs_vision = match self.cfg.vision_mode {
                    crate::config::VisionMode::Always => true,
                    crate::config::VisionMode::Never => false,
                    crate::config::VisionMode::Auto => interactive_count < 3,
                };
                self.state = EngineState::Planning;
                if needs_vision {
                    fx.push(Effect::CaptureShot);
                } else {
                    fx.push(Effect::RunNeedle);
                }
            }
            (EngineState::Planning, OrchestratorEvent::Vision(v)) => {
                self.last_vision = Some(v);
                fx.push(Effect::RunNeedle);
            }
            (EngineState::Planning, OrchestratorEvent::Plan(tc)) => {
                self.handle_tool_call(tc, &mut fx);
            }
            (EngineState::Planning, OrchestratorEvent::PlanFailed(code)) => {
                self.finish_task(
                    EngineState::Failed,
                    Outcome::Failed,
                    code.catalog().user_message,
                    Some(code),
                    &mut fx,
                );
            }
            (EngineState::AwaitingConfirmation, OrchestratorEvent::Transcript(answer)) => {
                // Spoken answer to a confirmation. Anything that is not a clear yes or no
                // (including Mika's own prompt picked up by the mic) is ignored.
                let request_id = self.confirmation.as_ref().map(|c| c.request_id);
                if let (Some(request_id), Some(approved)) = (request_id, parse_yes_no(&answer)) {
                    return self.step(OrchestratorEvent::Confirmation {
                        request_id,
                        approved,
                    });
                }
            }
            (
                EngineState::AwaitingConfirmation,
                OrchestratorEvent::Confirmation {
                    request_id,
                    approved,
                },
            ) => {
                let matches_id = self
                    .confirmation
                    .as_ref()
                    .is_some_and(|c| c.request_id == request_id);
                if !matches_id {
                    return fx;
                }
                self.confirmation = None;
                fx.push(Effect::EmitEvent(EngineEvent::ConfirmationResolved {
                    request_id,
                    approved,
                    timed_out: false,
                }));
                if approved {
                    if let Some((action, resolved)) = self.pending_action.take() {
                        self.state = EngineState::Executing;
                        self.answered_aloud = matches!(
                            action,
                            Action::System(mika_actions::SystemCommand::Tell { .. })
                        );
                        fx.push(Effect::Perform { action, resolved });
                    }
                } else {
                    self.pending_action = None;
                    self.finish_task(
                        EngineState::Cancelled,
                        Outcome::Cancelled,
                        "Cancelled.",
                        Some(ErrorCode::UserRejected),
                        &mut fx,
                    );
                }
            }
            (EngineState::AwaitingConfirmation, OrchestratorEvent::ConfirmationTimeout) => {
                if let Some(c) = self.confirmation.take() {
                    fx.push(Effect::EmitEvent(EngineEvent::ConfirmationResolved {
                        request_id: c.request_id,
                        approved: false,
                        timed_out: true,
                    }));
                }
                self.pending_action = None;
                self.finish_task(
                    EngineState::Cancelled,
                    Outcome::Cancelled,
                    "Approval timed out.",
                    Some(ErrorCode::ConfirmTimeout),
                    &mut fx,
                );
            }
            (EngineState::Executing, OrchestratorEvent::ActionDone(result)) => {
                self.handle_action_done(result, &mut fx);
            }
            (EngineState::Executing, OrchestratorEvent::StepTimeout) => {
                self.handle_action_done(ActionResult::Timeout, &mut fx);
            }
            (
                EngineState::Completed | EngineState::Failed | EngineState::Cancelled,
                OrchestratorEvent::ResultHoldElapsed,
            ) => {
                self.state = EngineState::Idle;
                self.task = None;
                self.current_screen = None;
                self.last_vision = None;
                self.pending_action = None;
                self.confirmation = None;
                self.seen_screen_actions.clear();
            }
            _ => {}
        }

        fx
    }

    fn start_task(&mut self, command: &str, source: Source, fx: &mut Vec<Effect>) {
        // The clock keeps ids unique across app restarts, which reset the sequence.
        let id = format!("task-{}-{}", self.now_ms, self.next_task_seq);
        self.next_task_seq += 1;
        self.retries_for_step = 0;
        self.goal = None;
        self.answered_aloud = false;
        self.seen_screen_actions.clear();
        self.verifying_after_action = false;
        self.state = EngineState::Understanding;
        self.task = Some(TaskView {
            task_id: id.clone(),
            command: command.to_string(),
            source,
            target_app: None,
            started_ms: self.now_ms,
            finished_ms: None,
            steps: Vec::new(),
            planned_total: None,
            result: None,
        });
        fx.push(Effect::Trace(
            TraceKind::TaskStarted,
            serde_json::json!({ "command": command }),
        ));
    }

    fn route_and_dispatch(&mut self, cmd: &str, fx: &mut Vec<Effect>) {
        match route_command(cmd, &[]) {
            Route::Cancel => {
                self.finish_task(
                    EngineState::Cancelled,
                    Outcome::Cancelled,
                    "Stopped.",
                    Some(ErrorCode::Cancelled),
                    fx,
                );
            }
            Route::Fast(action) => {
                if let Some(t) = self.task.as_mut() {
                    t.source = Source::Fast;
                    t.planned_total = Some(1);
                }
                match action {
                    // Replies are spoken by the engine, not performed on the device.
                    Action::Speak { .. } => self.handle_tool_call(ToolCall::new(action), fx),
                    action => self.dispatch_action(action, fx),
                }
            }
            Route::Model(goal) => {
                self.goal = Some(goal);
                self.state = EngineState::Observing;
                fx.push(Effect::CaptureUi);
            }
            Route::Macro(_) => {
                self.state = EngineState::Observing;
                fx.push(Effect::CaptureUi);
            }
        }
    }

    fn handle_tool_call(&mut self, tc: ToolCall, fx: &mut Vec<Effect>) {
        match tc.action {
            Action::Done { summary } => {
                self.finish_task(
                    EngineState::Completed,
                    Outcome::Completed,
                    &summary,
                    None,
                    fx,
                );
            }
            Action::Fail { reason } => {
                self.finish_task(
                    EngineState::Failed,
                    Outcome::Failed,
                    &reason,
                    Some(ErrorCode::ActionFailed),
                    fx,
                );
            }
            Action::Speak { text } => {
                if self.task.as_ref().is_some_and(|t| t.source == Source::Fast) {
                    // The reply is the whole task: it becomes the spoken result.
                    self.finish_task(EngineState::Completed, Outcome::Completed, &text, None, fx);
                } else {
                    let title = Action::Speak { text: text.clone() }.step_title(None);
                    self.push_step(title, StepStatus::Done);
                    fx.push(Effect::Speak(text));
                    self.state = EngineState::Observing;
                    fx.push(Effect::CaptureUi);
                }
            }
            Action::AskUser { question } => {
                let title = Action::AskUser {
                    question: question.clone(),
                }
                .step_title(None);
                self.push_step(title, StepStatus::WaitingUser);
                self.awaiting_dictation = true;
                self.state = EngineState::Listening;
                fx.push(Effect::Speak(question));
                fx.push(Effect::StartListening);
            }
            action => {
                // Step limit check.
                let step_count = self.task.as_ref().map_or(0, |t| t.steps.len() as u32);
                if step_count >= self.cfg.max_steps {
                    self.finish_task(
                        EngineState::Failed,
                        Outcome::Failed,
                        "Reached the step limit.",
                        Some(ErrorCode::StepLimit),
                        fx,
                    );
                    return;
                }

                // Loop detection.
                if self.cfg.loop_detection {
                    let hash = self.current_screen.as_ref().map_or(0, |s| s.screen_hash);
                    let key = (hash, action.function_name());
                    if !self.seen_screen_actions.insert(key) {
                        self.finish_task(
                            EngineState::Failed,
                            Outcome::Failed,
                            "Mika repeated the same action.",
                            Some(ErrorCode::LoopDetected),
                            fx,
                        );
                        return;
                    }
                }

                self.dispatch_action(action, fx);
            }
        }
    }

    fn dispatch_action(&mut self, action: Action, fx: &mut Vec<Effect>) {
        let fg_pkg = self
            .current_screen
            .as_ref()
            .map(|s| s.package.clone())
            .unwrap_or_default();
        let ctx = PolicyContext {
            foreground_package: fg_pkg.clone(),
            target_package: match &action {
                Action::OpenApp { package, .. } => package.clone(),
                _ => None,
            },
            user_dictated_and_confirmed: self.dictated_text.is_some(),
        };

        match validate_action(&action, self.current_screen.as_ref(), &ctx, &self.cfg) {
            Decision::Block(code) => {
                fx.push(Effect::Trace(
                    TraceKind::PolicyDecision,
                    serde_json::json!({ "decision": "block", "code": code.as_u32() }),
                ));
                self.finish_task(
                    EngineState::Failed,
                    Outcome::Failed,
                    code.catalog().user_message,
                    Some(code),
                    fx,
                );
            }
            Decision::Confirm(cat) => {
                let resolved = self.resolve_for_action(&action);
                let label = self.label_for_action(&action);
                let title = action.step_title(label.as_deref());
                let req_id = self.next_confirm_id;
                self.next_confirm_id += 1;
                let conf = ConfirmationView {
                    request_id: req_id,
                    category: cat,
                    action_text: title.clone(),
                    target_app: fg_pkg,
                    content: match &action {
                        Action::TypeText { text, .. } => Some(text.clone()),
                        _ => None,
                    },
                    reason: format!("Requires confirmation ({cat:?})"),
                    expires_ms: self.now_ms + u64::from(self.cfg.confirmation_timeout_ms),
                };
                let prompt = format!("Should I {}? Say yes or no.", title.to_lowercase());
                self.push_step(title, StepStatus::WaitingUser);
                self.pending_action = Some((action, resolved));
                self.confirmation = Some(conf.clone());
                self.state = EngineState::AwaitingConfirmation;
                fx.push(Effect::Trace(
                    TraceKind::PolicyDecision,
                    serde_json::json!({ "decision": "confirm", "category": cat }),
                ));
                fx.push(Effect::Speak(prompt));
                fx.push(Effect::EmitEvent(EngineEvent::ConfirmationRequested(conf)));
            }
            Decision::Allow => {
                let resolved = self.resolve_for_action(&action);
                let label = self.label_for_action(&action);
                let title = action.step_title(label.as_deref());
                self.push_step(title, StepStatus::InProgress);
                self.pending_action = Some((action.clone(), resolved.clone()));
                self.state = EngineState::Executing;
                fx.push(Effect::Trace(
                    TraceKind::PolicyDecision,
                    serde_json::json!({ "decision": "allow" }),
                ));
                self.answered_aloud = matches!(
                    action,
                    Action::System(mika_actions::SystemCommand::Tell { .. })
                );
                fx.push(Effect::Perform { action, resolved });
            }
        }
    }

    fn handle_action_done(&mut self, result: ActionResult, fx: &mut Vec<Effect>) {
        match result {
            ActionResult::Ok => {
                self.retries_for_step = 0;
                self.mark_last_step(StepStatus::Done);
                let is_fast_single = self
                    .task
                    .as_ref()
                    .is_some_and(|t| t.source == Source::Fast && t.planned_total == Some(1));
                if is_fast_single {
                    // Say what was done ("Turn Flashlight on"), not a bare "Done.".
                    let summary = self
                        .task
                        .as_ref()
                        .and_then(|t| t.steps.last())
                        .map_or_else(|| "Done.".to_string(), |s| s.title.clone());
                    self.finish_task(
                        EngineState::Completed,
                        Outcome::Completed,
                        &summary,
                        None,
                        fx,
                    );
                } else {
                    self.verifying_after_action = true;
                    self.state = EngineState::Observing;
                    fx.push(Effect::CaptureUi);
                }
            }
            ActionResult::NotFound | ActionResult::Timeout | ActionResult::Failed(_) => {
                if self.retries_for_step < self.cfg.retry_max {
                    self.retries_for_step += 1;
                    if let Some((action, resolved)) = self.pending_action.clone() {
                        self.answered_aloud = matches!(
                            action,
                            Action::System(mika_actions::SystemCommand::Tell { .. })
                        );
                        fx.push(Effect::Perform { action, resolved });
                        return;
                    }
                }
                self.mark_last_step(StepStatus::Failed);
                let code = match result {
                    ActionResult::NotFound => ErrorCode::ElementNotFound,
                    ActionResult::Timeout => ErrorCode::StepTimeout,
                    _ => ErrorCode::ActionFailed,
                };
                self.finish_task(
                    EngineState::Failed,
                    Outcome::Failed,
                    code.catalog().user_message,
                    Some(code),
                    fx,
                );
            }
            ActionResult::Blocked(reason) => {
                self.mark_last_step(StepStatus::Failed);
                self.finish_task(
                    EngineState::Failed,
                    Outcome::Failed,
                    &reason,
                    Some(ErrorCode::PolicyBlocked),
                    fx,
                );
            }
        }
    }

    fn resolve_for_action(&self, action: &Action) -> Option<ResolvedNode> {
        let screen = self.current_screen.as_ref()?;
        match action {
            Action::TapElement { id: Some(id), .. }
            | Action::LongPress { id }
            | Action::TypeText { id: Some(id), .. }
            | Action::Scroll { id: Some(id), .. } => screen.resolve_node(*id),
            _ => None,
        }
    }

    fn label_for_action(&self, action: &Action) -> Option<String> {
        let screen = self.current_screen.as_ref()?;
        match action {
            Action::TapElement { id: Some(id), .. } | Action::LongPress { id } => {
                screen.get(*id).map(|n| n.label.clone())
            }
            _ => None,
        }
    }

    fn push_step(&mut self, title: String, status: StepStatus) {
        if let Some(t) = self.task.as_mut() {
            let idx = t.steps.len() as u32;
            t.steps.push(StepView {
                index: idx,
                title,
                status,
                detail: None,
                duration_ms: None,
            });
        }
    }

    fn mark_last_step(&mut self, status: StepStatus) {
        if let Some(t) = self.task.as_mut() {
            if let Some(last) = t.steps.last_mut() {
                last.status = status;
            }
        }
    }

    fn finish_task(
        &mut self,
        state: EngineState,
        outcome: Outcome,
        summary: &str,
        failure: Option<ErrorCode>,
        fx: &mut Vec<Effect>,
    ) {
        self.state = state;
        self.confirmation = None;
        self.pending_action = None;
        let res = TaskResult {
            outcome,
            summary: summary.to_string(),
            failure,
        };
        if let Some(t) = self.task.as_mut() {
            t.finished_ms = Some(self.now_ms);
            t.result = Some(res.clone());
        }
        fx.push(Effect::Trace(
            TraceKind::TaskFinished,
            serde_json::json!({ "outcome": outcome, "summary": summary }),
        ));
        if self.cfg.spoken_responses && !self.answered_aloud {
            fx.push(Effect::Speak(summary.to_string()));
        }
        self.answered_aloud = false;
        fx.push(Effect::Finish(res));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mika_pruner::{Flags, PNode, Role, ScrollHint};

    fn screen_with_send() -> PrunedScreen {
        PrunedScreen {
            package: "com.example.chat".into(),
            screen_w: 1080,
            screen_h: 2400,
            nodes: vec![PNode {
                id: 1,
                role: Role::Button,
                label: "Send".into(),
                bounds: [800, 2000, 1000, 2100],
                flags: Flags {
                    clickable: true,
                    enabled: true,
                    ..Flags::default()
                },
                raw_idx: 5,
                view_id: None,
            }],
            screen_hash: 42,
            scroll_hint: ScrollHint::default(),
        }
    }

    #[test]
    fn cancel_from_every_active_state_is_immediate() {
        let start = std::time::Instant::now();
        for &s in EngineState::ALL_ACTIVE {
            let mut o = Orchestrator::for_test_in_state(s);
            let fx = o.step(OrchestratorEvent::Cancel);
            assert_eq!(o.state(), EngineState::Cancelled, "failed from {s:?}");
            assert!(fx.iter().any(|e| matches!(e, Effect::Finish(_))));
        }
        assert!(start.elapsed().as_millis() < 200);
    }

    #[test]
    fn fast_path_open_settings_completes_without_model() {
        let mut o = Orchestrator::new(EngineConfig::default());
        let fx = o.step(OrchestratorEvent::TextCommand("open settings".into()));
        assert_eq!(o.state(), EngineState::Executing);
        assert!(fx.iter().any(|e| matches!(
            e,
            Effect::Perform {
                action: Action::OpenApp { .. },
                ..
            }
        )));

        let fx2 = o.step(OrchestratorEvent::ActionDone(ActionResult::Ok));
        assert_eq!(o.state(), EngineState::Completed);
        assert!(fx2.iter().any(|e| matches!(
            e,
            Effect::Finish(TaskResult {
                outcome: Outcome::Completed,
                ..
            })
        )));

        o.step(OrchestratorEvent::ResultHoldElapsed);
        assert_eq!(o.state(), EngineState::Idle);
    }

    #[test]
    fn model_loop_with_confirmation_approve_and_reject() {
        // Approve flow
        let mut o = Orchestrator::new(EngineConfig::default());
        o.step(OrchestratorEvent::TextCommand("send hi".into()));
        assert_eq!(o.state(), EngineState::Observing);

        o.step(OrchestratorEvent::Screen(screen_with_send()));
        assert_eq!(o.state(), EngineState::Planning);

        let fx = o.step(OrchestratorEvent::Plan(ToolCall::new(Action::TapElement {
            id: Some(1),
            text: None,
        })));
        assert_eq!(o.state(), EngineState::AwaitingConfirmation);
        let req_id = o.confirmation().unwrap().request_id;
        assert!(fx
            .iter()
            .any(|e| matches!(e, Effect::EmitEvent(EngineEvent::ConfirmationRequested(_)))));

        let fx_approve = o.step(OrchestratorEvent::Confirmation {
            request_id: req_id,
            approved: true,
        });
        assert_eq!(o.state(), EngineState::Executing);
        assert!(fx_approve
            .iter()
            .any(|e| matches!(e, Effect::Perform { .. })));

        o.step(OrchestratorEvent::ActionDone(ActionResult::Ok));
        assert_eq!(o.state(), EngineState::Observing);
        o.step(OrchestratorEvent::Screen(screen_with_send()));
        o.step(OrchestratorEvent::Plan(ToolCall::new(Action::Done {
            summary: "Sent".into(),
        })));
        assert_eq!(o.state(), EngineState::Completed);

        // Reject flow
        let mut o2 = Orchestrator::new(EngineConfig::default());
        o2.step(OrchestratorEvent::TextCommand("send hi".into()));
        o2.step(OrchestratorEvent::Screen(screen_with_send()));
        o2.step(OrchestratorEvent::Plan(ToolCall::new(Action::TapElement {
            id: Some(1),
            text: None,
        })));
        let req2 = o2.confirmation().unwrap().request_id;
        o2.step(OrchestratorEvent::Confirmation {
            request_id: req2,
            approved: false,
        });
        assert_eq!(o2.state(), EngineState::Cancelled);
    }

    #[test]
    fn loop_detection_and_step_limit() {
        let cfg = EngineConfig {
            max_steps: 5,
            ..Default::default()
        };
        let mut o = Orchestrator::new(cfg);
        o.step(OrchestratorEvent::TextCommand("do something".into()));
        o.step(OrchestratorEvent::Screen(screen_with_send()));
        o.step(OrchestratorEvent::Plan(ToolCall::new(Action::Back)));
        o.step(OrchestratorEvent::ActionDone(ActionResult::Ok));
        o.step(OrchestratorEvent::Screen(screen_with_send()));
        let fx = o.step(OrchestratorEvent::Plan(ToolCall::new(Action::Back)));
        assert_eq!(o.state(), EngineState::Failed);
        assert!(fx.iter().any(|e| matches!(
            e,
            Effect::Finish(TaskResult {
                failure: Some(ErrorCode::LoopDetected),
                ..
            })
        )));
    }

    #[test]
    fn retries_once_before_failing() {
        let mut o = Orchestrator::new(EngineConfig::default()); // retry_max = 1
        o.step(OrchestratorEvent::TextCommand("open settings".into()));
        let fx1 = o.step(OrchestratorEvent::ActionDone(ActionResult::NotFound));
        // Retries once while staying in Executing.
        assert_eq!(o.state(), EngineState::Executing);
        assert!(fx1.iter().any(|e| matches!(e, Effect::Perform { .. })));

        let fx2 = o.step(OrchestratorEvent::ActionDone(ActionResult::NotFound));
        assert_eq!(o.state(), EngineState::Failed);
        assert!(fx2.iter().any(|e| matches!(
            e,
            Effect::Finish(TaskResult {
                failure: Some(ErrorCode::ElementNotFound),
                ..
            })
        )));
    }

    #[test]
    fn spoken_yes_no_parsing() {
        assert_eq!(parse_yes_no("Yes."), Some(true));
        assert_eq!(parse_yes_no("yeah go ahead"), Some(true));
        assert_eq!(parse_yes_no("No, don't."), Some(false));
        assert_eq!(parse_yes_no("cancel that"), Some(false));
        // Mika's own prompt echoing back through the mic must never approve.
        assert_eq!(parse_yes_no("Should I send? Say yes or no."), None);
        assert_eq!(parse_yes_no("what's the weather"), None);
        assert_eq!(parse_yes_no("nobody"), None);
    }

    #[test]
    fn ask_user_dictation_flow_and_confirmation() {
        let mut o = Orchestrator::new(EngineConfig::default());
        o.step(OrchestratorEvent::TextCommand("reply to Sam".into()));
        o.step(OrchestratorEvent::Screen(screen_with_send()));

        let fx_ask = o.step(OrchestratorEvent::Plan(ToolCall::new(Action::AskUser {
            question: "What should I say?".into(),
        })));
        assert_eq!(o.state(), EngineState::Listening);
        assert!(fx_ask
            .iter()
            .any(|e| matches!(e, Effect::Speak(q) if q == "What should I say?")));
        assert!(fx_ask.iter().any(|e| matches!(e, Effect::StartListening)));

        let fx_ans = o.step(OrchestratorEvent::Transcript("On my way".into()));
        assert_eq!(o.state(), EngineState::Planning);
        assert_eq!(o.dictated_text(), Some("On my way"));
        assert!(fx_ans.iter().any(|e| matches!(e, Effect::RunNeedle)));

        o.step(OrchestratorEvent::Plan(ToolCall::new(Action::TypeText {
            id: Some(1),
            text: "On my way".into(),
            submit: true,
        })));
        assert_eq!(o.state(), EngineState::AwaitingConfirmation);
        assert_eq!(
            o.confirmation().unwrap().content.as_deref(),
            Some("On my way")
        );
    }
}
