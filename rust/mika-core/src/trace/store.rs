//! JSONL trace writer, reader, query, export, delete, and retention purge (`docs/04`, `schemas/trace-event.schema.json`).

use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{ErrorCode, MikaError};
use crate::events::TaskSummary;
use crate::state::Outcome;

/// Trace event kind matching `schemas/trace-event.schema.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceKind {
    TaskStarted,
    Transcript,
    Route,
    State,
    ScreenObserved,
    VisionResult,
    ModelCall,
    ToolCall,
    PolicyDecision,
    Confirmation,
    ActionResult,
    Verification,
    ModeChanged,
    ConfigChanged,
    Warning,
    TaskFinished,
}

/// Single JSONL trace line (`v = 1`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TraceEvent {
    pub v: u32,
    pub task_id: String,
    pub seq: u64,
    pub ts_ms: u64,
    pub kind: TraceKind,
    pub data: serde_json::Value,
}

impl TraceEvent {
    pub fn new(
        task_id: impl Into<String>,
        seq: u64,
        ts_ms: u64,
        kind: TraceKind,
        data: serde_json::Value,
    ) -> Self {
        Self {
            v: 1,
            task_id: task_id.into(),
            seq,
            ts_ms,
            kind,
            data,
        }
    }
}

/// Query filter for `TraceStore::list_tasks`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskQuery {
    pub limit: Option<u32>,
    pub offset: Option<u32>,
    pub outcome: Option<Outcome>,
    pub search: Option<String>,
}

/// File-backed JSONL trace store with per-task metadata summaries.
#[derive(Clone, Debug)]
pub struct TraceStore {
    dir: PathBuf,
}

impl TraceStore {
    pub fn new(dir: impl AsRef<Path>) -> Result<Self, MikaError> {
        let dir = dir.as_ref().to_path_buf();
        if !dir.as_os_str().is_empty() {
            fs::create_dir_all(&dir).map_err(|e| {
                MikaError::new(ErrorCode::Internal, format!("create traces dir: {e}"))
            })?;
        }
        Ok(Self { dir })
    }

    fn jsonl_path(&self, task_id: &str) -> PathBuf {
        self.dir.join(format!("{task_id}.jsonl"))
    }

    fn meta_path(&self, task_id: &str) -> PathBuf {
        self.dir.join(format!("{task_id}.meta.json"))
    }

    /// Appends one `TraceEvent` as a single JSONL line.
    pub fn append(&self, event: &TraceEvent) -> Result<(), MikaError> {
        if self.dir.as_os_str().is_empty() {
            return Ok(());
        }
        let path = self.jsonl_path(&event.task_id);
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| MikaError::new(ErrorCode::Internal, format!("open trace: {e}")))?;
        let line = serde_json::to_string(event)
            .map_err(|e| MikaError::new(ErrorCode::Internal, format!("serialize trace: {e}")))?;
        writeln!(file, "{line}")
            .map_err(|e| MikaError::new(ErrorCode::Internal, format!("write trace: {e}")))?;
        Ok(())
    }

    /// Writes/overwrites the `TaskSummary` metadata file for a task.
    pub fn save_summary(&self, summary: &TaskSummary) -> Result<(), MikaError> {
        if self.dir.as_os_str().is_empty() {
            return Ok(());
        }
        let path = self.meta_path(&summary.task_id);
        let json = serde_json::to_string(summary)
            .map_err(|e| MikaError::new(ErrorCode::Internal, format!("serialize summary: {e}")))?;
        fs::write(&path, json)
            .map_err(|e| MikaError::new(ErrorCode::Internal, format!("write summary: {e}")))?;
        Ok(())
    }

    /// Lists task summaries matching `query`, sorted newest first.
    pub fn list_tasks(&self, query: &TaskQuery) -> Result<Vec<TaskSummary>, MikaError> {
        if self.dir.as_os_str().is_empty() || !self.dir.exists() {
            return Ok(Vec::new());
        }
        let mut summaries = Vec::new();
        let entries = fs::read_dir(&self.dir)
            .map_err(|e| MikaError::new(ErrorCode::Internal, format!("read traces dir: {e}")))?;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("json")
                && path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .is_some_and(|n| n.ends_with(".meta.json"))
            {
                if let Ok(raw) = fs::read_to_string(&path) {
                    if let Ok(summary) = serde_json::from_str::<TaskSummary>(&raw) {
                        summaries.push(summary);
                    }
                }
            }
        }

        // Filter by outcome and search query.
        if let Some(outcome) = query.outcome {
            summaries.retain(|s| s.outcome == outcome);
        }
        if let Some(ref search) = query.search {
            let needle = search.to_ascii_lowercase();
            if !needle.is_empty() {
                summaries.retain(|s| {
                    s.command.to_ascii_lowercase().contains(&needle)
                        || s.summary.to_ascii_lowercase().contains(&needle)
                        || s.target_app
                            .as_deref()
                            .unwrap_or("")
                            .to_ascii_lowercase()
                            .contains(&needle)
                });
            }
        }

        // Sort newest first.
        summaries.sort_by(|a, b| {
            b.started_ms
                .cmp(&a.started_ms)
                .then_with(|| b.task_id.cmp(&a.task_id))
        });

        let offset = query.offset.unwrap_or(0) as usize;
        let limit = query.limit.unwrap_or(u32::MAX) as usize;
        Ok(summaries.into_iter().skip(offset).take(limit).collect())
    }

    /// Reads all `TraceEvent`s for `task_id`.
    pub fn get_trace(&self, task_id: &str) -> Result<Vec<TraceEvent>, MikaError> {
        let path = self.jsonl_path(task_id);
        let file = File::open(&path).map_err(|e| {
            MikaError::new(ErrorCode::Internal, format!("open trace {task_id}: {e}"))
        })?;
        let reader = BufReader::new(file);
        let mut events = Vec::new();
        for line in reader.lines() {
            let line = line.map_err(|e| {
                MikaError::new(ErrorCode::Internal, format!("read trace line: {e}"))
            })?;
            if line.trim().is_empty() {
                continue;
            }
            let ev: TraceEvent = serde_json::from_str(&line).map_err(|e| {
                MikaError::new(ErrorCode::Internal, format!("parse trace line: {e}"))
            })?;
            events.push(ev);
        }
        Ok(events)
    }

    /// Exports the raw JSONL contents for `task_id`.
    pub fn export_trace(&self, task_id: &str) -> Result<String, MikaError> {
        let path = self.jsonl_path(task_id);
        fs::read_to_string(&path).map_err(|e| {
            MikaError::new(ErrorCode::Internal, format!("export trace {task_id}: {e}"))
        })
    }

    /// Deletes both `.jsonl` and `.meta.json` for `task_id`.
    pub fn delete_trace(&self, task_id: &str) -> Result<(), MikaError> {
        let jsonl = self.jsonl_path(task_id);
        let meta = self.meta_path(task_id);
        if jsonl.exists() {
            fs::remove_file(&jsonl)
                .map_err(|e| MikaError::new(ErrorCode::Internal, format!("delete jsonl: {e}")))?;
        }
        if meta.exists() {
            fs::remove_file(&meta)
                .map_err(|e| MikaError::new(ErrorCode::Internal, format!("delete meta: {e}")))?;
        }
        Ok(())
    }

    /// Purges tasks older than `older_than_days` relative to `now_ms`.
    /// If `older_than_days` is `None`, deletes all tasks. Returns count of deleted tasks.
    pub fn purge_traces(
        &self,
        older_than_days: Option<u32>,
        now_ms: u64,
    ) -> Result<u32, MikaError> {
        if self.dir.as_os_str().is_empty() || !self.dir.exists() {
            return Ok(0);
        }
        let cutoff_ms = older_than_days.map(|days| {
            let window_ms = u64::from(days) * 24 * 60 * 60 * 1000;
            now_ms.saturating_sub(window_ms)
        });

        let all = self.list_tasks(&TaskQuery::default())?;
        let mut deleted = 0u32;
        for s in all {
            let should_delete = match cutoff_ms {
                None => true,
                Some(cutoff) => s.started_ms < cutoff,
            };
            if should_delete {
                self.delete_trace(&s.task_id)?;
                deleted += 1;
            }
        }
        Ok(deleted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Source;

    fn temp_dir(name: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!("mika_trace_test_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        p
    }

    #[test]
    fn write_read_export_and_delete_trace() {
        let dir = temp_dir("basic");
        let store = TraceStore::new(&dir).unwrap();

        let ev = TraceEvent::new(
            "task-1",
            0,
            1_000,
            TraceKind::TaskStarted,
            serde_json::json!({"command": "open settings"}),
        );
        store.append(&ev).unwrap();

        let summary = TaskSummary {
            task_id: "task-1".into(),
            command: "open settings".into(),
            source: Source::Fast,
            target_app: Some("com.android.settings".into()),
            started_ms: 1_000,
            duration_ms: 120,
            step_count: 1,
            outcome: Outcome::Completed,
            summary: "Opened Settings".into(),
            failure: None,
        };
        store.save_summary(&summary).unwrap();

        let events = store.get_trace("task-1").unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].v, 1);

        let exported = store.export_trace("task-1").unwrap();
        assert!(exported.contains("\"task_started\""));

        let listed = store.list_tasks(&TaskQuery::default()).unwrap();
        assert_eq!(listed.len(), 1);

        store.delete_trace("task-1").unwrap();
        assert!(store.list_tasks(&TaskQuery::default()).unwrap().is_empty());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn purge_1000_tasks_by_retention() {
        let dir = temp_dir("purge1000");
        let store = TraceStore::new(&dir).unwrap();
        let now_ms = 100 * 24 * 60 * 60 * 1000u64;
        let old_ms = 50 * 24 * 60 * 60 * 1000u64; // 50 days ago

        for i in 0..1000u32 {
            let task_id = format!("task-{i:04}");
            let started_ms = if i < 600 { old_ms } else { now_ms - 1000 };
            let ev = TraceEvent::new(
                &task_id,
                0,
                started_ms,
                TraceKind::TaskStarted,
                serde_json::json!({"i": i}),
            );
            store.append(&ev).unwrap();
            store
                .save_summary(&TaskSummary {
                    task_id,
                    command: "cmd".into(),
                    source: Source::Text,
                    target_app: None,
                    started_ms,
                    duration_ms: 10,
                    step_count: 1,
                    outcome: Outcome::Completed,
                    summary: "ok".into(),
                    failure: None,
                })
                .unwrap();
        }

        let purged = store.purge_traces(Some(30), now_ms).unwrap();
        assert_eq!(purged, 600);
        let remaining = store.list_tasks(&TaskQuery::default()).unwrap();
        assert_eq!(remaining.len(), 400);

        let _ = fs::remove_dir_all(&dir);
    }
}
