#![forbid(unsafe_code)]
//! PC test & benchmark harness for Mika (`docs/29-task-breakdown.md` T2.11).

use std::env;
use std::fs;
use std::process::ExitCode;
use std::time::Instant;

use mika_actions::{Action, ActionResult, ToolCall};
use mika_core::{
    route_command, validate_macro, Effect, EngineConfig, EngineState, Orchestrator,
    OrchestratorEvent, TraceEvent,
};
use mika_models::mock::MockToolModel;
use mika_models::{PlanRequest, ToolModel};
use mika_pruner::{prune, RawNode, RawUiTree};

fn print_usage() {
    eprintln!(
        "mika-cli v{}
Usage:
  mika-cli route <command>
  mika-cli prune <raw-tree.json>
  mika-cli plan <goal> --tree <raw-tree.json>
  mika-cli replay <trace.jsonl>
  mika-cli bench [--iterations N]
  mika-cli validate-macro <macro.json>
  mika-cli run <command> [--tree <raw-tree.json>]
  mika-cli version",
        env!("CARGO_PKG_VERSION")
    );
}

fn cmd_route(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("error: missing <command>");
        return ExitCode::FAILURE;
    }
    let cmd = args.join(" ");
    let route = route_command(&cmd, &[]);
    println!("{route:?}");
    ExitCode::SUCCESS
}

fn cmd_prune(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("error: missing <raw-tree.json>");
        return ExitCode::FAILURE;
    };
    let raw = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error reading {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let tree: RawUiTree = match serde_json::from_str(&raw) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error parsing RawUiTree JSON: {e}");
            return ExitCode::FAILURE;
        }
    };
    let pruned = prune(&tree);
    println!(
        "hash={:#018x} nodes={} scrollable={}",
        pruned.screen_hash,
        pruned.nodes.len(),
        pruned.scroll_hint.has_scrollable
    );
    print!("{}", pruned.to_prompt_text());
    ExitCode::SUCCESS
}

fn cmd_plan(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("error: missing <goal>");
        return ExitCode::FAILURE;
    }
    let mut tree_path: Option<&str> = None;
    let mut goal_parts = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--tree" && i + 1 < args.len() {
            tree_path = Some(&args[i + 1]);
            i += 2;
        } else {
            goal_parts.push(args[i].as_str());
            i += 1;
        }
    }
    let Some(path) = tree_path else {
        eprintln!("error: --tree <raw-tree.json> is required");
        return ExitCode::FAILURE;
    };
    let raw = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error reading {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let tree: RawUiTree = match serde_json::from_str(&raw) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error parsing RawUiTree JSON: {e}");
            return ExitCode::FAILURE;
        }
    };
    let pruned = prune(&tree);
    let req = PlanRequest {
        goal: goal_parts.join(" "),
        screen: pruned.to_prompt_text(),
        vision: None,
        history: Vec::new(),
        tools_json: "[]".into(),
    };
    let mut mock = MockToolModel::new([Ok(ToolCall::new(Action::Done {
        summary: "Mock plan".into(),
    }))]);
    match mock.plan(&req) {
        Ok(tc) => {
            println!("prompt:\n{}", req.screen);
            println!(
                "tool_call:\n{}",
                serde_json::to_string_pretty(&tc).unwrap_or_default()
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("plan error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_replay(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("error: missing <trace.jsonl>");
        return ExitCode::FAILURE;
    };
    let raw = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error reading {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut count = 0usize;
    for (idx, line) in raw.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<TraceEvent>(line) {
            Ok(ev) if ev.v == 1 => count += 1,
            Ok(ev) => {
                eprintln!("line {}: unsupported trace version {}", idx + 1, ev.v);
                return ExitCode::FAILURE;
            }
            Err(e) => {
                eprintln!("line {}: invalid TraceEvent: {e}", idx + 1);
                return ExitCode::FAILURE;
            }
        }
    }
    println!("replayed {count} valid trace events");
    ExitCode::SUCCESS
}

fn cmd_bench(args: &[String]) -> ExitCode {
    let mut iterations = 200usize;
    if args.len() >= 2 && args[0] == "--iterations" {
        if let Ok(n) = args[1].parse::<usize>() {
            iterations = n.max(1);
        }
    }

    let mut nodes = Vec::with_capacity(500);
    for i in 0..500u32 {
        let y = ((i % 40) as i32) * 50;
        nodes.push(RawNode {
            idx: i,
            parent: if i == 0 { -1 } else { 0 },
            class_name: if i % 3 == 0 {
                "android.widget.Button".into()
            } else {
                "android.widget.TextView".into()
            },
            package: "com.example.bench".into(),
            text: Some(format!("Item {i}")),
            content_desc: None,
            hint: None,
            view_id: None,
            bounds: [10, y, 500, y + 40],
            clickable: i % 3 == 0,
            long_clickable: false,
            scrollable: false,
            editable: false,
            checkable: false,
            checked: false,
            enabled: true,
            focused: false,
            visible: true,
            password: false,
        });
    }
    let tree = RawUiTree {
        nodes,
        screen_w: 1080,
        screen_h: 2400,
        package: "com.example.bench".into(),
        ts_ms: 0,
    };

    let mut samples_us = Vec::with_capacity(iterations);
    for _ in 0..iterations {
        let t0 = Instant::now();
        let _ = prune(&tree);
        samples_us.push(t0.elapsed().as_micros() as u64);
    }
    samples_us.sort_unstable();
    let p50 = samples_us[(samples_us.len() - 1) * 50 / 100];
    let p95 = samples_us[(samples_us.len() - 1) * 95 / 100];
    println!("pruner bench (500 nodes, {iterations} iters): p50={p50}us p95={p95}us");
    ExitCode::SUCCESS
}

fn cmd_validate_macro(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("error: missing <macro.json>");
        return ExitCode::FAILURE;
    };
    let raw = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error reading {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let res = validate_macro(&raw, &EngineConfig::default());
    println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
    if res.valid {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn cmd_run(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("error: missing <command>");
        return ExitCode::FAILURE;
    }

    let mut tree_path: Option<&str> = None;
    let mut cmd_parts = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--tree" {
            if i + 1 >= args.len() {
                eprintln!("error: --tree requires a path");
                return ExitCode::FAILURE;
            }
            tree_path = Some(&args[i + 1]);
            i += 2;
        } else {
            cmd_parts.push(args[i].as_str());
            i += 1;
        }
    }
    let command = cmd_parts.join(" ");

    let screen = if let Some(path) = tree_path {
        let raw = match fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("error reading {path}: {e}");
                return ExitCode::FAILURE;
            }
        };
        let tree: RawUiTree = match serde_json::from_str(&raw) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("error parsing RawUiTree JSON: {e}");
                return ExitCode::FAILURE;
            }
        };
        prune(&tree)
    } else {
        mika_pruner::PrunedScreen {
            package: "com.android.launcher".into(),
            screen_w: 1080,
            screen_h: 2400,
            nodes: Vec::new(),
            screen_hash: 0,
            scroll_hint: Default::default(),
        }
    };

    let mut mock_tool = MockToolModel::new([Ok(ToolCall::new(Action::Done {
        summary: "Mock completed".into(),
    }))]);
    let mut orch = Orchestrator::new(EngineConfig::default());
    let mut fx = orch.step(OrchestratorEvent::TextCommand(command.clone()));

    let mut safety_guard = 0u32;
    while !orch.state().is_terminal() && orch.state() != EngineState::Idle {
        safety_guard += 1;
        if safety_guard > 32 {
            eprintln!("error: mock run exceeded 32 iterations");
            return ExitCode::FAILURE;
        }

        let mut next_event = None;
        for effect in fx.drain(..) {
            match effect {
                Effect::CaptureUi => {
                    next_event = Some(OrchestratorEvent::Screen(screen.clone()));
                }
                Effect::RunNeedle => {
                    let req = PlanRequest {
                        goal: command.clone(),
                        screen: screen.to_prompt_text(),
                        vision: None,
                        history: Vec::new(),
                        tools_json: "{}".into(),
                    };
                    match mock_tool.plan(&req) {
                        Ok(tc) => next_event = Some(OrchestratorEvent::Plan(tc)),
                        Err(_) => {
                            next_event = Some(OrchestratorEvent::PlanFailed(
                                mika_core::ErrorCode::ModelInferFailed,
                            ))
                        }
                    }
                }
                Effect::Perform { action, .. } => {
                    println!("perform: {action:?}");
                    next_event = Some(OrchestratorEvent::ActionDone(ActionResult::Ok));
                }
                Effect::Speak(msg) => {
                    println!("speak: {msg}");
                }
                Effect::Finish(res) => {
                    println!("finish: {res:?}");
                }
                _ => {}
            }
        }
        if let Some(ev) = next_event {
            fx = orch.step(ev);
        } else {
            break;
        }
    }

    println!("final_state={:?}", orch.state());
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(sub) = args.first().map(String::as_str) else {
        print_usage();
        return ExitCode::FAILURE;
    };
    let rest = &args[1..];
    match sub {
        "route" => cmd_route(rest),
        "prune" => cmd_prune(rest),
        "plan" => cmd_plan(rest),
        "replay" => cmd_replay(rest),
        "bench" => cmd_bench(rest),
        "validate-macro" => cmd_validate_macro(rest),
        "run" => cmd_run(rest),
        "version" => {
            println!("mika-cli v{}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        _ => {
            print_usage();
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_end_to_end_fast_path_run_succeeds() {
        let code = cmd_run(&["open".into(), "settings".into()]);
        assert_eq!(code, ExitCode::SUCCESS);
    }

    #[test]
    fn mock_end_to_end_model_run_succeeds() {
        let code = cmd_run(&["send".into(), "hello".into()]);
        assert_eq!(code, ExitCode::SUCCESS);
    }

    #[test]
    fn pruner_bench_runs_cleanly() {
        let code = cmd_bench(&["--iterations".into(), "10".into()]);
        assert_eq!(code, ExitCode::SUCCESS);
    }
}
