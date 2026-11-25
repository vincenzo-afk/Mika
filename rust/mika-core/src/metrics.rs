//! Latency histograms and counters (`docs/26-diagnostics-and-metrics.md`).
//!
//! Unavailable metrics are always `None`, never defaulted to `0`.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

pub const HISTOGRAM_CAP: usize = 200;

/// Percentile summary for a latency stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageStats {
    pub p50_ms: Option<u32>,
    pub p95_ms: Option<u32>,
    pub count: u64,
}

/// Rolling window of up to `HISTOGRAM_CAP` latency samples in milliseconds.
#[derive(Clone, Debug, Default)]
pub struct LatencyHistogram {
    samples: VecDeque<u32>,
    total_count: u64,
}

impl LatencyHistogram {
    pub fn record(&mut self, ms: u32) {
        if self.samples.len() >= HISTOGRAM_CAP {
            self.samples.pop_front();
        }
        self.samples.push_back(ms);
        self.total_count += 1;
    }

    pub fn summary(&self) -> StageStats {
        if self.samples.is_empty() {
            return StageStats {
                p50_ms: None,
                p95_ms: None,
                count: 0,
            };
        }
        let mut sorted: Vec<u32> = self.samples.iter().copied().collect();
        sorted.sort_unstable();
        let n = sorted.len();
        let p50 = sorted[(n - 1) * 50 / 100];
        let p95 = sorted[(n - 1) * 95 / 100];
        StageStats {
            p50_ms: Some(p50),
            p95_ms: Some(p95),
            count: self.total_count,
        }
    }
}

/// Snapshot of all engine metrics (`docs/26-diagnostics-and-metrics.md`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetricsSnapshot {
    pub stt_final: StageStats,
    pub ui_capture: StageStats,
    pub prune: StageStats,
    pub vision: StageStats,
    pub needle: StageStats,
    pub judge: StageStats,
    pub action: StageStats,
    pub task_total: StageStats,
    pub wake_to_first_action: StageStats,
    pub tasks_completed: u64,
    pub tasks_failed: u64,
    pub tasks_cancelled: u64,
    pub policy_blocks: u64,
    pub confirmations: u64,
    pub retries: u64,
    pub loop_detections: u64,
    pub engine_uptime_ms: u64,
}

#[derive(Debug, Default)]
pub struct MetricsCollector {
    pub stt_final: LatencyHistogram,
    pub ui_capture: LatencyHistogram,
    pub prune: LatencyHistogram,
    pub vision: LatencyHistogram,
    pub needle: LatencyHistogram,
    pub judge: LatencyHistogram,
    pub action: LatencyHistogram,
    pub task_total: LatencyHistogram,
    pub wake_to_first_action: LatencyHistogram,
    pub tasks_completed: u64,
    pub tasks_failed: u64,
    pub tasks_cancelled: u64,
    pub policy_blocks: u64,
    pub confirmations: u64,
    pub retries: u64,
    pub loop_detections: u64,
}

impl MetricsCollector {
    pub fn snapshot(&self, uptime_ms: u64) -> MetricsSnapshot {
        MetricsSnapshot {
            stt_final: self.stt_final.summary(),
            ui_capture: self.ui_capture.summary(),
            prune: self.prune.summary(),
            vision: self.vision.summary(),
            needle: self.needle.summary(),
            judge: self.judge.summary(),
            action: self.action.summary(),
            task_total: self.task_total.summary(),
            wake_to_first_action: self.wake_to_first_action.summary(),
            tasks_completed: self.tasks_completed,
            tasks_failed: self.tasks_failed,
            tasks_cancelled: self.tasks_cancelled,
            policy_blocks: self.policy_blocks,
            confirmations: self.confirmations,
            retries: self.retries,
            loop_detections: self.loop_detections,
            engine_uptime_ms: uptime_ms,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_histogram_reports_none_not_zero() {
        let collector = MetricsCollector::default();
        let snap = collector.snapshot(500);
        assert_eq!(snap.needle.p50_ms, None);
        assert_eq!(snap.needle.p95_ms, None);
        assert_eq!(snap.needle.count, 0);
    }

    #[test]
    fn histogram_computes_p50_and_p95() {
        let mut h = LatencyHistogram::default();
        for v in 1..=100 {
            h.record(v);
        }
        let s = h.summary();
        assert_eq!(s.p50_ms, Some(50));
        assert_eq!(s.p95_ms, Some(95));
        assert_eq!(s.count, 100);
    }
}
