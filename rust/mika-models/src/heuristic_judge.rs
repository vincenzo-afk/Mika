//! Deterministic heuristic `JudgeModel` fallback (`docs/05-model-layer.md` §6).

use std::collections::HashSet;

use crate::traits::{JudgeModel, ModelBackend};
use crate::types::{BackendAvailability, JudgeRequest, ModelError};

/// Heuristic candidate scorer using token overlap between `goal` and candidate `label` + `context`.
#[derive(Debug, Default)]
pub struct HeuristicJudgeModel;

impl JudgeModel for HeuristicJudgeModel {
    fn rank(&mut self, req: &JudgeRequest) -> Result<Vec<(u16, f32)>, ModelError> {
        let goal_tokens: HashSet<String> = tokenize(&req.goal);
        let mut scored: Vec<(u16, f32)> = req
            .candidates
            .iter()
            .map(|c| {
                let mut cand_tokens = tokenize(&c.label);
                cand_tokens.extend(tokenize(&c.context));
                let score = if goal_tokens.is_empty() || cand_tokens.is_empty() {
                    0.0
                } else {
                    let overlap = goal_tokens.intersection(&cand_tokens).count() as f32;
                    (overlap / goal_tokens.len() as f32).clamp(0.0, 1.0)
                };
                (c.id, score)
            })
            .collect();

        scored.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        Ok(scored)
    }
}

impl ModelBackend for HeuristicJudgeModel {
    fn id(&self) -> &'static str {
        "heuristic-judge"
    }

    fn available(&self) -> BackendAvailability {
        BackendAvailability::Available
    }
}

fn tokenize(s: &str) -> HashSet<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| t.len() >= 2)
        .map(ToString::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::JudgeCandidate;

    #[test]
    fn ranks_matching_candidate_highest() {
        let mut judge = HeuristicJudgeModel;
        let req = JudgeRequest {
            goal: "tap send message button".into(),
            candidates: vec![
                JudgeCandidate {
                    id: 1,
                    label: "Cancel".into(),
                    context: "dialog".into(),
                },
                JudgeCandidate {
                    id: 2,
                    label: "Send".into(),
                    context: "message compose button".into(),
                },
            ],
        };
        let ranked = judge.rank(&req).unwrap();
        assert_eq!(ranked[0].0, 2);
        assert!(ranked[0].1 > ranked[1].1);
    }
}

