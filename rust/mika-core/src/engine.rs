//! `MikaEngine` runtime and host callback traits (`docs/04-rust-core.md` §1–2).

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use mika_actions::{Action, ActionResult, LoweredAction, LoweredActionKind};
use mika_models::{
    HistoryEntry, JudgeCandidate, JudgeModel, JudgeRequest, ModelId, ModelManager, ModelManifest,
    ModelStatus, PlanRequest, Screenshot, SpeechEvent, SpeechModel, ToolModel, VisionModel,
};
use mika_pruner::{prune, RawUiTree};
use serde::{Deserialize, Serialize};

use crate::config::{ConfigApplyResult, ConfirmPrefs, EngineConfig};
use crate::error::{ErrorCode, MikaError};
use crate::events::{EngineEvent, TaskSummary};
use crate::macros::{validate_macro, MacroValidation};
use crate::metrics::{MetricsCollector, MetricsSnapshot};
use crate::orchestrator::{Effect, Orchestrator, OrchestratorEvent};
use crate::policy::denylist::{DEFAULT_DENYLIST, LOCKED_DENYLIST};
use crate::state::{
    ConfirmCategory, EngineSnapshot, EngineState, EngineStatus, OperatingMode, Outcome,
};
use crate::trace::{TaskQuery, TraceEvent, TraceKind, TraceStore};

/// Installed app metadata returned by `AppCatalog`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppInfo {
    pub label: String,
    pub package: String,
}

/// Read-only view of active safety policy for S23/S25.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyView {
    pub locked_denylist: Vec<String>,
    pub default_denylist: Vec<String>,
    pub user_denylist: Vec<String>,
    pub confirm: ConfirmPrefs,
    pub locked_categories: Vec<ConfirmCategory>,
}

/// Diagnostics report for S32 (`docs/26-diagnostics-and-metrics.md`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticsReport {
    pub status: EngineStatus,
    pub mode: OperatingMode,
    pub state: EngineState,
    pub uptime_ms: u64,
    pub ffi_version: u32,
    pub models: Vec<ModelStatus>,
    pub a11y_connected: bool,
    pub aapm_enabled: Option<bool>,
    pub mic_available: bool,
    pub internet_permission: bool,
    pub last_error: Option<ErrorCode>,
}

/// Host callback: observe UI tree and screenshots.
pub trait Observer: Send + Sync {
    fn capture_ui(&self) -> Result<RawUiTree, MikaError>;
    fn capture_screenshot(&self) -> Result<Screenshot, MikaError>;
    fn foreground_package(&self) -> String;
}

/// Host callback: execute a lowered action via `AccessibilityService`.
pub trait Actuator: Send + Sync {
    fn perform(&self, action: LoweredAction) -> ActionResult;
}

/// Host callback: text-to-speech output.
pub trait Speaker: Send + Sync {
    fn say(&self, text: String);
    fn stop(&self);
}

/// Host callback: receive engine state snapshots and one-shot events.
pub trait EngineListener: Send + Sync {
    fn on_snapshot(&self, snapshot: EngineSnapshot);
    fn on_event(&self, event: EngineEvent);
}

/// Host callback: query installed apps.
pub trait AppCatalog: Send + Sync {
    fn installed_apps(&self) -> Vec<AppInfo>;
    fn resolve(&self, name: String) -> Option<AppInfo>;
}

/// Host callback: query device/OS security & hardware state.
pub trait DeviceInfo: Send + Sync {
    fn aapm_enabled(&self) -> Option<bool>;
    fn a11y_connected(&self) -> bool;
    fn mic_available(&self) -> bool;
    fn battery_pct(&self) -> Option<u8>;
    fn thermal_status(&self) -> Option<u8>;
}

/// Bundle of all host callbacks implemented by Kotlin.
pub struct HostCallbacks {
    pub observer: Arc<dyn Observer>,
    pub actuator: Arc<dyn Actuator>,
    pub speaker: Arc<dyn Speaker>,
    pub listener: Arc<dyn EngineListener>,
    pub apps: Arc<dyn AppCatalog>,
    pub device: Arc<dyn DeviceInfo>,
}

/// Optional on-device model trait implementations attached to `MikaEngine`.
#[derive(Default)]
pub struct ModelSuite {
    pub speech: Option<Box<dyn SpeechModel>>,
    pub vision: Option<Box<dyn VisionModel>>,
    pub tool: Option<Box<dyn ToolModel>>,
    pub judge: Option<Box<dyn JudgeModel>>,
}

struct EngineInner {
    cfg: EngineConfig,
    status: EngineStatus,
    mode: OperatingMode,
    orch: Orchestrator,
    traces: TraceStore,
    models: ModelManager,
    suite: ModelSuite,
    metrics: MetricsCollector,
    input_level: Option<f32>,
    seq: u64,
    last_error: Option<ErrorCode>,
    started_at: Instant,
}

/// Thread-safe cognitive engine runtime owned by `EngineHost` (or `mika-ffi`).
pub struct MikaEngine {
    inner: Mutex<EngineInner>,
    host: HostCallbacks,
}

impl MikaEngine {
    /// Initializes `MikaEngine`, computing initial `OperatingMode` and emitting `Ready`.
    pub fn new(cfg: EngineConfig, host: HostCallbacks) -> Result<Arc<Self>, MikaError> {
        Self::with_models(cfg, host, ModelSuite::default())
    }

    /// Initializes `MikaEngine` with explicit `ModelSuite` trait implementations.
    pub fn with_models(
        cfg: EngineConfig,
        host: HostCallbacks,
        suite: ModelSuite,
    ) -> Result<Arc<Self>, MikaError> {
        let traces = TraceStore::new(&cfg.traces_dir)?;
        let models = ModelManager::new(&cfg.models_dir, ModelManifest::default());
        let mode = compute_operating_mode(&host, &models, suite.tool.is_some());
        let orch = Orchestrator::new(cfg.clone());

        let inner = EngineInner {
            cfg,
            status: EngineStatus::Ready,
            mode,
            orch,
            traces,
            models,
            suite,
            metrics: MetricsCollector::default(),
            input_level: None,
            seq: 1,
            last_error: None,
            started_at: Instant::now(),
        };

        let engine = Arc::new(Self {
            inner: Mutex::new(inner),
            host,
        });
        let snap = engine.snapshot();
        engine.host.listener.on_snapshot(snap);
        Ok(engine)
    }

    pub fn shutdown(&self) {
        self.cancel();
        self.host.speaker.stop();
    }

    pub fn update_config(&self, new_cfg: EngineConfig) -> ConfigApplyResult {
        let mut guard = self.inner.lock().expect("engine mutex");
        let mut requires_restart = Vec::new();
        if guard.cfg.models_dir != new_cfg.models_dir {
            requires_restart.push("models_dir".to_string());
        }
        if guard.cfg.traces_dir != new_cfg.traces_dir {
            requires_restart.push("traces_dir".to_string());
        }
        guard.cfg = new_cfg;
        ConfigApplyResult {
            applied: vec!["runtime_config".to_string()],
            requires_restart,
        }
    }

    pub fn pause(&self) {
        let snap = {
            let mut guard = self.inner.lock().expect("engine mutex");
            guard.status = EngineStatus::Paused;
            guard.seq += 1;
            build_snapshot(&guard)
        };
        self.host.listener.on_snapshot(snap);
    }

    pub fn resume(&self) {
        let snap = {
            let mut guard = self.inner.lock().expect("engine mutex");
            guard.status = EngineStatus::Ready;
            let has_tool = guard.suite.tool.is_some();
            guard.mode = compute_operating_mode(&self.host, &guard.models, has_tool);
            guard.seq += 1;
            build_snapshot(&guard)
        };
        self.host.listener.on_snapshot(snap);
    }

    /// Feeds a 20 ms PCM16 audio frame into `SpeechModel` (Whistle) if attached.
    pub fn push_audio(&self, pcm16_mono_16k: Vec<i16>) {
        let event = {
            let mut guard = self.inner.lock().expect("engine mutex");
            let Some(ref mut speech) = guard.suite.speech else {
                return;
            };
            let ev = speech.feed(&pcm16_mono_16k);
            if let SpeechEvent::Level(lvl) = ev {
                guard.input_level = Some(lvl.clamp(0.0, 1.0));
            }
            ev
        };

        match event {
            SpeechEvent::WakeWord => self.dispatch_event(OrchestratorEvent::Wake),
            SpeechEvent::Final(text) => self.dispatch_event(OrchestratorEvent::Transcript(text)),
            SpeechEvent::Partial(text) => self.host.listener.on_event(EngineEvent::Heard(text)),
            SpeechEvent::Silence | SpeechEvent::Level(_) => {}
        }
    }

    pub fn start_listening(&self) {
        self.dispatch_event(OrchestratorEvent::MicStart);
    }

    /// Appends one event to the active task's trace, when tracing is on.
    fn trace(&self, kind: TraceKind, data: serde_json::Value) {
        let guard = self.inner.lock().expect("engine mutex");
        if !guard.cfg.trace_enabled {
            return;
        }
        if let Some(t) = guard.orch.task() {
            let ev = TraceEvent::new(&t.task_id, guard.seq, now_epoch_ms(), kind, data);
            let _ = guard.traces.append(&ev);
        }
    }

    /// Blocks until the screen reflects the last action: a launched app is in the foreground
    /// (up to 4 s), and any other UI change has had a moment to render. Observing earlier reads
    /// the previous screen and makes the next step act on stale elements.
    fn wait_for_settle(&self, launched_package: Option<&str>) {
        const POLL: std::time::Duration = std::time::Duration::from_millis(100);
        const SETTLE: std::time::Duration = std::time::Duration::from_millis(450);
        if let Some(pkg) = launched_package {
            let deadline = Instant::now() + std::time::Duration::from_secs(4);
            while Instant::now() < deadline && self.host.observer.foreground_package() != pkg {
                std::thread::sleep(POLL);
            }
        }
        std::thread::sleep(SETTLE);
    }

    pub fn submit_text(&self, text: String) {
        // The AccessibilityService can connect after init; pick that up before acting.
        {
            let mut guard = self.inner.lock().expect("engine mutex");
            let has_tool = guard.suite.tool.is_some();
            guard.mode = compute_operating_mode(&self.host, &guard.models, has_tool);
        }
        self.dispatch_event(OrchestratorEvent::TextCommand(text));
    }

    pub fn run_macro(&self, macro_id: String) {
        self.dispatch_event(OrchestratorEvent::TextCommand(macro_id));
    }

    pub fn cancel(&self) {
        self.host.speaker.stop();
        self.dispatch_event(OrchestratorEvent::Cancel);
    }

    pub fn respond_confirmation(&self, request_id: u64, approved: bool) {
        self.dispatch_event(OrchestratorEvent::Confirmation {
            request_id,
            approved,
        });
    }

    pub fn snapshot(&self) -> EngineSnapshot {
        let guard = self.inner.lock().expect("engine mutex");
        build_snapshot(&guard)
    }

    pub fn list_tasks(&self, q: TaskQuery) -> Vec<TaskSummary> {
        let guard = self.inner.lock().expect("engine mutex");
        guard.traces.list_tasks(&q).unwrap_or_default()
    }

    pub fn get_trace(&self, task_id: String) -> Result<Vec<TraceEvent>, MikaError> {
        let guard = self.inner.lock().expect("engine mutex");
        guard.traces.get_trace(&task_id)
    }

    pub fn export_trace(&self, task_id: String) -> Result<String, MikaError> {
        let guard = self.inner.lock().expect("engine mutex");
        guard.traces.export_trace(&task_id)
    }

    pub fn delete_trace(&self, task_id: String) -> Result<(), MikaError> {
        let guard = self.inner.lock().expect("engine mutex");
        guard.traces.delete_trace(&task_id)
    }

    pub fn purge_traces(&self, older_than_days: Option<u32>) -> u32 {
        let guard = self.inner.lock().expect("engine mutex");
        guard
            .traces
            .purge_traces(older_than_days, now_epoch_ms())
            .unwrap_or(0)
    }

    pub fn models(&self) -> Vec<ModelStatus> {
        let guard = self.inner.lock().expect("engine mutex");
        guard.models.statuses()
    }

    pub fn model_import(&self, id: ModelId, path: String) -> Result<ModelStatus, MikaError> {
        let mut guard = self.inner.lock().expect("engine mutex");
        let st = guard
            .models
            .import_file(id, Path::new(&path))
            .map_err(|e| MikaError::new(ErrorCode::ModelChecksumMismatch, e.to_string()))?;
        self.host
            .listener
            .on_event(EngineEvent::ModelStatusChanged(st.clone()));
        Ok(st)
    }

    pub fn model_verify(&self, id: ModelId) -> Result<ModelStatus, MikaError> {
        let mut guard = self.inner.lock().expect("engine mutex");
        guard
            .models
            .verify(id)
            .map_err(|e| MikaError::new(ErrorCode::ModelChecksumMismatch, e.to_string()))
    }

    pub fn model_load(&self, id: ModelId) -> Result<ModelStatus, MikaError> {
        let mut guard = self.inner.lock().expect("engine mutex");
        let st = guard
            .models
            .mark_loaded(id, "mock", now_epoch_ms(), None)
            .map_err(|e| MikaError::new(ErrorCode::ModelLoadFailed, e.to_string()))?;
        self.host
            .listener
            .on_event(EngineEvent::ModelStatusChanged(st.clone()));
        Ok(st)
    }

    pub fn model_remove(&self, id: ModelId) -> Result<(), MikaError> {
        let mut guard = self.inner.lock().expect("engine mutex");
        guard
            .models
            .remove(id)
            .map_err(|e| MikaError::new(ErrorCode::Internal, e.to_string()))
    }

    pub fn metrics(&self) -> MetricsSnapshot {
        let guard = self.inner.lock().expect("engine mutex");
        let uptime = guard.started_at.elapsed().as_millis() as u64;
        guard.metrics.snapshot(uptime)
    }

    pub fn diagnostics(&self, ffi_version: u32) -> DiagnosticsReport {
        let guard = self.inner.lock().expect("engine mutex");
        DiagnosticsReport {
            status: guard.status.clone(),
            mode: guard.mode,
            state: guard.orch.state(),
            uptime_ms: guard.started_at.elapsed().as_millis() as u64,
            ffi_version,
            models: guard.models.statuses(),
            a11y_connected: self.host.device.a11y_connected(),
            aapm_enabled: self.host.device.aapm_enabled(),
            mic_available: self.host.device.mic_available(),
            internet_permission: false,
            last_error: guard.last_error,
        }
    }

    pub fn validate_macro(&self, json: String) -> MacroValidation {
        let guard = self.inner.lock().expect("engine mutex");
        validate_macro(&json, &guard.cfg)
    }

    pub fn app_policy(&self) -> PolicyView {
        let guard = self.inner.lock().expect("engine mutex");
        PolicyView {
            locked_denylist: LOCKED_DENYLIST.iter().map(|s| (*s).to_string()).collect(),
            default_denylist: DEFAULT_DENYLIST.iter().map(|s| (*s).to_string()).collect(),
            user_denylist: guard.cfg.app_denylist.clone(),
            confirm: guard.cfg.confirm.clone(),
            locked_categories: guard.cfg.locked_categories.clone(),
        }
    }

    fn dispatch_event(&self, initial: OrchestratorEvent) {
        let mut queue = vec![initial];
        while let Some(ev) = queue.pop() {
            let (effects, snap) = {
                let mut guard = self.inner.lock().expect("engine mutex");
                guard.orch.set_now_ms(now_epoch_ms());
                let fx = guard.orch.step(ev);
                let awaiting = guard.orch.state() == EngineState::AwaitingConfirmation;
                if let Some(ref mut speech) = guard.suite.speech {
                    speech.set_awaiting_answer(awaiting);
                }
                guard.seq += 1;
                let snap = build_snapshot(&guard);
                (fx, snap)
            };
            self.host.listener.on_snapshot(snap);

            for effect in effects {
                match effect {
                    Effect::CaptureUi => match self.host.observer.capture_ui() {
                        Ok(tree) => {
                            let t0 = Instant::now();
                            let pruned = prune(&tree);
                            let us = t0.elapsed().as_millis() as u32;
                            let mut guard = self.inner.lock().expect("engine mutex");
                            guard.metrics.prune.record(us);
                            queue.push(OrchestratorEvent::Screen(pruned));
                        }
                        Err(e) => {
                            queue.push(OrchestratorEvent::Fatal(e.code, e.message));
                        }
                    },
                    Effect::Perform { action, resolved } => {
                        let screen = {
                            let guard = self.inner.lock().expect("engine mutex");
                            guard.orch.current_screen().cloned()
                        };
                        let lowered =
                            lower_action(&action, resolved, &self.host.apps, screen.as_ref(), 8000);
                        match lowered {
                            Ok(act) => {
                                let launched = match &act.kind {
                                    LoweredActionKind::OpenApp { package } => Some(package.clone()),
                                    _ => None,
                                };
                                self.trace(
                                    TraceKind::ToolCall,
                                    serde_json::json!({
                                        "action": serde_json::to_value(&action).unwrap_or_default(),
                                        "lowered": format!("{:?}", act.kind),
                                    }),
                                );
                                let t0 = Instant::now();
                                let res = self.host.actuator.perform(act);
                                let ms = t0.elapsed().as_millis() as u32;
                                if matches!(res, ActionResult::Ok) {
                                    self.wait_for_settle(launched.as_deref());
                                }
                                {
                                    let mut guard = self.inner.lock().expect("engine mutex");
                                    guard.metrics.action.record(ms);
                                }
                                queue.push(OrchestratorEvent::ActionDone(res));
                            }
                            Err(e) => {
                                queue.push(OrchestratorEvent::Fatal(e.code, e.message));
                            }
                        }
                    }
                    Effect::Speak(text) => {
                        self.host.speaker.say(text.clone());
                        self.host.listener.on_event(EngineEvent::Spoke(text));
                    }
                    Effect::EmitEvent(ev) => {
                        self.host.listener.on_event(ev);
                    }
                    Effect::Trace(kind, data) => {
                        let guard = self.inner.lock().expect("engine mutex");
                        if guard.cfg.trace_enabled {
                            if let Some(t) = guard.orch.task() {
                                let ev = TraceEvent::new(
                                    &t.task_id,
                                    guard.seq,
                                    now_epoch_ms(),
                                    kind,
                                    data,
                                );
                                let _ = guard.traces.append(&ev);
                            }
                        }
                    }
                    Effect::Finish(res) => {
                        let mut guard = self.inner.lock().expect("engine mutex");
                        match res.outcome {
                            Outcome::Completed => guard.metrics.tasks_completed += 1,
                            Outcome::Failed => {
                                guard.metrics.tasks_failed += 1;
                                guard.last_error = res.failure;
                            }
                            Outcome::Cancelled => guard.metrics.tasks_cancelled += 1,
                        }
                        if let Some(t) = guard.orch.task() {
                            let summary = TaskSummary {
                                task_id: t.task_id.clone(),
                                command: t.command.clone(),
                                source: t.source,
                                target_app: t.target_app.clone(),
                                started_ms: t.started_ms,
                                duration_ms: t
                                    .finished_ms
                                    .unwrap_or(t.started_ms)
                                    .saturating_sub(t.started_ms),
                                step_count: t.steps.len() as u32,
                                outcome: res.outcome,
                                summary: res.summary.clone(),
                                failure: res.failure,
                            };
                            if guard.cfg.trace_enabled {
                                let _ = guard.traces.save_summary(&summary);
                            }
                            self.host
                                .listener
                                .on_event(EngineEvent::TaskFinished(summary));
                        }
                    }
                    Effect::CaptureShot => match self.host.observer.capture_screenshot() {
                        Ok(shot) => {
                            let res = {
                                let mut guard = self.inner.lock().expect("engine mutex");
                                if let Some(ref mut vision) = guard.suite.vision {
                                    let t0 = Instant::now();
                                    let analyzed = vision.analyze(&shot);
                                    let ms = t0.elapsed().as_millis() as u32;
                                    guard.metrics.vision.record(ms);
                                    Some(analyzed)
                                } else {
                                    None
                                }
                            };
                            match res {
                                Some(Ok(v)) => queue.push(OrchestratorEvent::Vision(v)),
                                _ => queue.push(OrchestratorEvent::Vision(
                                    mika_models::VisionContext {
                                        width: shot.width,
                                        height: shot.height,
                                        texts: Vec::new(),
                                        objects: Vec::new(),
                                        relations: Vec::new(),
                                    },
                                )),
                            }
                        }
                        Err(_) => {
                            // Secure window or unavailable screenshot -> fall back to tree-only planning.
                            queue.push(OrchestratorEvent::Vision(mika_models::VisionContext {
                                width: 0,
                                height: 0,
                                texts: Vec::new(),
                                objects: Vec::new(),
                                relations: Vec::new(),
                            }));
                        }
                    },
                    Effect::RunVision => {}
                    Effect::RunNeedle => {
                        let plan_res = {
                            let mut guard = self.inner.lock().expect("engine mutex");
                            let goal = guard
                                .orch
                                .goal()
                                .map(str::to_string)
                                .or_else(|| guard.orch.task().map(|t| t.command.clone()))
                                .unwrap_or_default();
                            let screen_text = guard
                                .orch
                                .current_screen()
                                .map(|s| s.to_prompt_text())
                                .unwrap_or_default();
                            let vision = guard.orch.last_vision().cloned();
                            let history: Vec<HistoryEntry> = guard
                                .orch
                                .task()
                                .map(|t| {
                                    t.steps
                                        .iter()
                                        .map(|s| HistoryEntry {
                                            action: s.title.clone(),
                                            args: String::new(),
                                            result: format!("{:?}", s.status),
                                        })
                                        .collect()
                                })
                                .unwrap_or_default();

                            let req = PlanRequest {
                                goal: goal.clone(),
                                screen: screen_text,
                                vision,
                                history,
                                tools_json: "[]".into(),
                            };

                            if let Some(ref mut tool) = guard.suite.tool {
                                let t0 = Instant::now();
                                let res = tool.plan(&req);
                                let ms = t0.elapsed().as_millis() as u32;
                                guard.metrics.needle.record(ms);

                                // Optional Laya judge refinement if confidence is low.
                                if let Ok(mut tc) = res {
                                    if guard.cfg.judge_enabled
                                        && tc.confidence < guard.cfg.judge_threshold
                                        && matches!(tc.action, Action::TapElement { .. })
                                    {
                                        let candidates: Vec<JudgeCandidate> = guard
                                            .orch
                                            .current_screen()
                                            .map(|s| {
                                                s.nodes
                                                    .iter()
                                                    .filter(|n| n.flags.is_interactive())
                                                    .map(|n| JudgeCandidate {
                                                        id: n.id,
                                                        label: n.label.clone(),
                                                        context: n.role.to_string(),
                                                    })
                                                    .collect()
                                            })
                                            .unwrap_or_default();
                                        if !candidates.is_empty() {
                                            if let Some(ref mut judge) = guard.suite.judge {
                                                let t_j = Instant::now();
                                                if let Ok(ranked) =
                                                    judge.rank(&JudgeRequest { goal, candidates })
                                                {
                                                    let j_ms = t_j.elapsed().as_millis() as u32;
                                                    guard.metrics.judge.record(j_ms);
                                                    if let Some(&(best_id, best_score)) =
                                                        ranked.first()
                                                    {
                                                        if best_score > 0.0 {
                                                            tc.action = Action::TapElement {
                                                                id: Some(best_id),
                                                                text: None,
                                                            };
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    Ok(tc)
                                } else {
                                    res
                                }
                            } else {
                                Err(mika_models::ModelError::Missing(ModelId::Needle3))
                            }
                        };

                        match plan_res {
                            Ok(tc) => queue.push(OrchestratorEvent::Plan(tc)),
                            Err(mika_models::ModelError::Missing(_)) => {
                                queue.push(OrchestratorEvent::PlanFailed(ErrorCode::ModelMissing))
                            }
                            Err(mika_models::ModelError::ParseError(_)) => {
                                queue.push(OrchestratorEvent::PlanFailed(ErrorCode::PlanParseError))
                            }
                            Err(_) => queue
                                .push(OrchestratorEvent::PlanFailed(ErrorCode::ModelInferFailed)),
                        }
                    }
                    Effect::StartListening => {}
                }
            }
        }
    }
}

/// DuckDuckGo results URL for `query`, percent-encoding everything but unreserved characters.
fn duckduckgo_url(query: &str) -> String {
    let mut encoded = String::with_capacity(query.len() * 3);
    for b in query.trim().bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(b as char)
            }
            b' ' => encoded.push('+'),
            _ => encoded.push_str(&format!("%{b:02X}")),
        }
    }
    format!("https://duckduckgo.com/?q={encoded}")
}

fn lower_action(
    action: &mika_actions::Action,
    resolved: Option<mika_actions::ResolvedNode>,
    apps: &Arc<dyn AppCatalog>,
    screen: Option<&mika_pruner::PrunedScreen>,
    step_timeout_ms: u32,
) -> Result<LoweredAction, MikaError> {
    use mika_actions::{Action, LoweredActionKind};
    let kind = match action {
        Action::OpenApp { name, package } => {
            let pkg = if let Some(p) = package {
                p.clone()
            } else if let Some(n) = name {
                apps.resolve(n.clone())
                    .map(|info| info.package)
                    .unwrap_or_else(|| n.clone())
            } else {
                return Err(MikaError::new(
                    ErrorCode::ElementNotFound,
                    "No app name or package",
                ));
            };
            LoweredActionKind::OpenApp { package: pkg }
        }
        Action::TapElement { .. } => {
            let node = resolved.ok_or_else(|| {
                MikaError::new(ErrorCode::ElementNotFound, "TapElement target not resolved")
            })?;
            LoweredActionKind::TapNode { node }
        }
        Action::TapXy { x, y } => LoweredActionKind::TapXy { x: *x, y: *y },
        Action::LongPress { .. } => {
            let node = resolved.ok_or_else(|| {
                MikaError::new(ErrorCode::ElementNotFound, "LongPress target not resolved")
            })?;
            LoweredActionKind::LongPressNode { node }
        }
        Action::TypeText { text, submit, .. } => LoweredActionKind::TypeText {
            node: resolved,
            text: text.clone(),
            submit: *submit,
        },
        Action::Scroll { direction, .. } => LoweredActionKind::Scroll {
            direction: *direction,
            node: resolved,
        },
        Action::Swipe { x1, y1, x2, y2, ms } => LoweredActionKind::Swipe {
            x1: *x1,
            y1: *y1,
            x2: *x2,
            y2: *y2,
            ms: *ms,
        },
        Action::Back => LoweredActionKind::Back,
        Action::Home => LoweredActionKind::Home,
        Action::Recents => LoweredActionKind::Recents,
        Action::OpenNotifications => LoweredActionKind::OpenNotifications,
        Action::OpenQuickSettings => LoweredActionKind::OpenQuickSettings,
        Action::TakeScreenshot => LoweredActionKind::TakeScreenshot,
        // A plain on/off goes through the real system integration; brightness levels and
        // bare "toggle" keep the quick-settings path.
        Action::SetToggle {
            setting,
            on: Some(on),
            level: None,
        } => LoweredActionKind::System {
            command: mika_actions::SystemCommand::Toggle {
                setting: *setting,
                on: *on,
            },
        },
        Action::SetToggle { setting, on, level } => LoweredActionKind::SetToggle {
            setting: *setting,
            on: *on,
            level: *level,
        },
        Action::System(command) => LoweredActionKind::System {
            command: command.clone(),
        },
        Action::Wait { ms } => LoweredActionKind::Wait { ms: *ms },
        Action::WebSearch { query } => LoweredActionKind::OpenUrl {
            url: duckduckgo_url(query),
        },
        Action::Drag { from, to } => {
            let center = |id: u16| {
                screen
                    .and_then(|s| s.nodes.iter().find(|n| n.id == id))
                    .map(|n| {
                        (
                            (n.bounds[0] + n.bounds[2]) / 2,
                            (n.bounds[1] + n.bounds[3]) / 2,
                        )
                    })
                    .ok_or_else(|| {
                        MikaError::new(ErrorCode::ElementNotFound, "Drag element not on screen")
                    })
            };
            let (x1, y1) = center(*from)?;
            let (x2, y2) = center(*to)?;
            LoweredActionKind::Drag { x1, y1, x2, y2 }
        }
        // Handled by the orchestrator itself; nothing to perform on the device.
        Action::ReadScreen
        | Action::Speak { .. }
        | Action::AskUser { .. }
        | Action::Done { .. }
        | Action::Fail { .. } => LoweredActionKind::Wait { ms: 0 },
    };
    Ok(LoweredAction {
        kind,
        step_timeout_ms,
    })
}

fn compute_operating_mode(
    host: &HostCallbacks,
    models: &ModelManager,
    has_tool_model: bool,
) -> OperatingMode {
    if !host.device.a11y_connected() {
        return OperatingMode::VoiceOnly;
    }
    if host.device.aapm_enabled() == Some(true) {
        return OperatingMode::Deterministic;
    }
    let needle_loaded = has_tool_model
        || models
            .status(ModelId::Needle3)
            .is_some_and(|s| s.state == mika_models::ModelState::Loaded);
    if needle_loaded {
        OperatingMode::Full
    } else {
        OperatingMode::Deterministic
    }
}

fn build_snapshot(inner: &EngineInner) -> EngineSnapshot {
    let file_models_loaded = inner
        .models
        .statuses()
        .iter()
        .filter(|s| s.state == mika_models::ModelState::Loaded)
        .count() as u8;
    let suite_models_loaded = [
        inner.suite.speech.is_some(),
        inner.suite.vision.is_some(),
        inner.suite.tool.is_some(),
        inner.suite.judge.is_some(),
    ]
    .into_iter()
    .filter(|&present| present)
    .count() as u8;
    let models_loaded = file_models_loaded.max(suite_models_loaded);
    EngineSnapshot {
        status: inner.status.clone(),
        mode: inner.mode,
        state: inner.orch.state(),
        task: inner.orch.task().cloned(),
        mic_active: matches!(
            inner.orch.state(),
            EngineState::WakeDetected | EngineState::Listening
        ),
        input_level: inner.input_level,
        models_loaded,
        models_required: 4,
        confirmation: inner.orch.confirmation().cloned(),
        seq: inner.seq,
    }
}

fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mika_models::ImageFormat;

    struct DummyHost {
        snapshots: Mutex<Vec<EngineSnapshot>>,
        events: Mutex<Vec<EngineEvent>>,
    }

    impl DummyHost {
        fn new() -> Arc<Self> {
            Arc::new(Self {
                snapshots: Mutex::new(Vec::new()),
                events: Mutex::new(Vec::new()),
            })
        }
    }

    impl Observer for DummyHost {
        fn capture_ui(&self) -> Result<RawUiTree, MikaError> {
            Ok(RawUiTree {
                nodes: Vec::new(),
                screen_w: 1080,
                screen_h: 2400,
                package: "com.android.launcher".into(),
                ts_ms: 1,
            })
        }
        fn capture_screenshot(&self) -> Result<Screenshot, MikaError> {
            Ok(Screenshot {
                width: 1080,
                height: 2400,
                format: ImageFormat::Png,
                bytes: vec![],
            })
        }
        fn foreground_package(&self) -> String {
            "com.android.launcher".into()
        }
    }

    impl Actuator for DummyHost {
        fn perform(&self, _action: LoweredAction) -> ActionResult {
            ActionResult::Ok
        }
    }

    impl Speaker for DummyHost {
        fn say(&self, _text: String) {}
        fn stop(&self) {}
    }

    impl EngineListener for DummyHost {
        fn on_snapshot(&self, s: EngineSnapshot) {
            self.snapshots.lock().unwrap().push(s);
        }
        fn on_event(&self, e: EngineEvent) {
            self.events.lock().unwrap().push(e);
        }
    }

    impl AppCatalog for DummyHost {
        fn installed_apps(&self) -> Vec<AppInfo> {
            vec![AppInfo {
                label: "Settings".into(),
                package: "com.android.settings".into(),
            }]
        }
        fn resolve(&self, name: String) -> Option<AppInfo> {
            if name.eq_ignore_ascii_case("settings") {
                Some(AppInfo {
                    label: "Settings".into(),
                    package: "com.android.settings".into(),
                })
            } else {
                None
            }
        }
    }

    impl DeviceInfo for DummyHost {
        fn aapm_enabled(&self) -> Option<bool> {
            Some(false)
        }
        fn a11y_connected(&self) -> bool {
            true
        }
        fn mic_available(&self) -> bool {
            true
        }
        fn battery_pct(&self) -> Option<u8> {
            Some(85)
        }
        fn thermal_status(&self) -> Option<u8> {
            Some(0)
        }
    }

    #[test]
    fn engine_executes_fast_path_and_emits_snapshot_and_events() {
        let host_impl = DummyHost::new();
        let callbacks = HostCallbacks {
            observer: host_impl.clone(),
            actuator: host_impl.clone(),
            speaker: host_impl.clone(),
            listener: host_impl.clone(),
            apps: host_impl.clone(),
            device: host_impl.clone(),
        };

        let engine = MikaEngine::new(EngineConfig::default(), callbacks).unwrap();
        engine.submit_text("open settings".into());

        let snap = engine.snapshot();
        assert_eq!(snap.state, EngineState::Completed);
        assert_eq!(engine.metrics().tasks_completed, 1);
        assert!(!host_impl.snapshots.lock().unwrap().is_empty());
    }

    #[test]
    fn all_four_models_cowork_end_to_end_with_confirmation() {
        use mika_actions::ToolCall;
        use mika_models::mock::{MockSpeechModel, MockToolModel, MockVisionModel};
        use mika_models::{HeuristicJudgeModel, VisionContext};
        use mika_pruner::RawNode;

        struct ChatObserver;
        impl Observer for ChatObserver {
            fn capture_ui(&self) -> Result<RawUiTree, MikaError> {
                Ok(RawUiTree {
                    nodes: vec![
                        RawNode {
                            idx: 1,
                            parent: 0,
                            class_name: "android.widget.Button".into(),
                            package: "com.example.chat".into(),
                            text: Some("Cancel".into()),
                            content_desc: None,
                            hint: None,
                            view_id: None,
                            bounds: [100, 2000, 300, 2100],
                            clickable: true,
                            long_clickable: false,
                            scrollable: false,
                            editable: false,
                            checkable: false,
                            checked: false,
                            enabled: true,
                            focused: false,
                            visible: true,
                            password: false,
                        },
                        RawNode {
                            idx: 2,
                            parent: 0,
                            class_name: "android.widget.Button".into(),
                            package: "com.example.chat".into(),
                            text: Some("Send message".into()),
                            content_desc: None,
                            hint: None,
                            view_id: None,
                            bounds: [800, 2000, 1000, 2100],
                            clickable: true,
                            long_clickable: false,
                            scrollable: false,
                            editable: false,
                            checkable: false,
                            checked: false,
                            enabled: true,
                            focused: false,
                            visible: true,
                            password: false,
                        },
                    ],
                    screen_w: 1080,
                    screen_h: 2400,
                    package: "com.example.chat".into(),
                    ts_ms: 1,
                })
            }
            fn capture_screenshot(&self) -> Result<Screenshot, MikaError> {
                Ok(Screenshot {
                    width: 1080,
                    height: 2400,
                    format: ImageFormat::Png,
                    bytes: vec![1, 2, 3],
                })
            }
            fn foreground_package(&self) -> String {
                "com.example.chat".into()
            }
        }

        let host_impl = DummyHost::new();
        let callbacks = HostCallbacks {
            observer: Arc::new(ChatObserver),
            actuator: host_impl.clone(),
            speaker: host_impl.clone(),
            listener: host_impl.clone(),
            apps: host_impl.clone(),
            device: host_impl.clone(),
        };

        let speech = MockSpeechModel::new([
            SpeechEvent::WakeWord,
            SpeechEvent::Final("send message to Sam".into()),
        ]);
        let vision = MockVisionModel::new([Ok(VisionContext {
            width: 1080,
            height: 2400,
            texts: vec![],
            objects: vec![],
            relations: vec![],
        })]);
        // Needle emits low-confidence TapElement(id=1 "Cancel"); Laya heuristic judge should
        // re-rank to id=2 ("Send message")!
        let tool = MockToolModel::new([
            Ok(ToolCall {
                action: Action::TapElement {
                    id: Some(1),
                    text: None,
                },
                confidence: 0.4,
                reason: Some("uncertain".into()),
            }),
            Ok(ToolCall::new(Action::Done {
                summary: "Message sent".into(),
            })),
        ]);
        let judge = HeuristicJudgeModel;

        let suite = ModelSuite {
            speech: Some(Box::new(speech)),
            vision: Some(Box::new(vision)),
            tool: Some(Box::new(tool)),
            judge: Some(Box::new(judge)),
        };

        let cfg = EngineConfig {
            judge_enabled: true,
            judge_threshold: 0.6,
            ..Default::default()
        };

        let engine = MikaEngine::with_models(cfg, callbacks, suite).unwrap();
        assert_eq!(engine.snapshot().mode, OperatingMode::Full);

        // 1. Wake word frame -> WakeDetected
        engine.push_audio(vec![0; 320]);
        assert_eq!(engine.snapshot().state, EngineState::WakeDetected);

        // 2. Spoken command -> Pruner -> Mirage -> Needle -> Laya -> Policy Confirm
        engine.push_audio(vec![0; 320]);
        let snap = engine.snapshot();
        assert_eq!(snap.state, EngineState::AwaitingConfirmation);
        let conf = snap.confirmation.expect("confirmation view");
        assert!(conf.action_text.contains("Send message"));

        // 3. User approves -> Actuator -> Done -> Completed
        engine.respond_confirmation(conf.request_id, true);
        let final_snap = engine.snapshot();
        assert_eq!(final_snap.state, EngineState::Completed);
        let metrics = engine.metrics();
        assert_eq!(metrics.tasks_completed, 1);
        assert_eq!(metrics.vision.count, 2);
        assert_eq!(metrics.needle.count, 2);
        assert_eq!(metrics.judge.count, 1);
        assert_eq!(metrics.action.count, 1);
    }
}
