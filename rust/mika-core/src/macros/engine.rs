//! Macro validation and management (`docs/25-macros-spec.md`, `schemas/macro.schema.json`).

use mika_actions::Action;
use serde::{Deserialize, Serialize};

use crate::config::EngineConfig;
use crate::policy::denylist;
use crate::router::{route_command, Route};

pub const MAX_MACRO_ACTIONS: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OnFailure {
    #[default]
    Stop,
    Skip,
    Continue,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub aliases: Vec<String>,
    #[serde(default)]
    pub on_failure: OnFailure,
    pub actions: Vec<Action>,
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationIssue {
    pub path: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroValidation {
    pub valid: bool,
    pub errors: Vec<ValidationIssue>,
    pub warnings: Vec<ValidationIssue>,
}

/// Validates a macro JSON string against `docs/25-macros-spec.md` rules.
pub fn validate_macro(json: &str, cfg: &EngineConfig) -> MacroValidation {
    let mut errors = Vec::new();
    let warnings = Vec::new();

    let macro_def: MacroDef = match serde_json::from_str(json) {
        Ok(m) => m,
        Err(e) => {
            errors.push(ValidationIssue {
                path: "$".into(),
                message: format!("Invalid macro JSON: {e}"),
            });
            return MacroValidation {
                valid: false,
                errors,
                warnings,
            };
        }
    };

    if macro_def.id.trim().is_empty() {
        errors.push(ValidationIssue {
            path: "$.id".into(),
            message: "Macro id cannot be empty".into(),
        });
    }
    if macro_def.name.trim().is_empty() {
        errors.push(ValidationIssue {
            path: "$.name".into(),
            message: "Macro name cannot be empty".into(),
        });
    }
    if macro_def.aliases.is_empty() || macro_def.aliases.len() > 5 {
        errors.push(ValidationIssue {
            path: "$.aliases".into(),
            message: "Aliases must contain 1 to 5 phrases".into(),
        });
    }

    for (i, alias) in macro_def.aliases.iter().enumerate() {
        if alias.trim().is_empty() {
            errors.push(ValidationIssue {
                path: format!("$.aliases[{i}]"),
                message: "Alias cannot be empty".into(),
            });
            continue;
        }
        // Check collision with built-in non-parameterized fast-path commands.
        match route_command(alias, &[]) {
            Route::Cancel => {
                errors.push(ValidationIssue {
                    path: format!("$.aliases[{i}]"),
                    message: format!("Alias \"{alias}\" collides with built-in cancel command"),
                });
            }
            Route::Fast(ref a) if !matches!(a, Action::OpenApp { .. }) => {
                errors.push(ValidationIssue {
                    path: format!("$.aliases[{i}]"),
                    message: format!("Alias \"{alias}\" collides with built-in fast-path command"),
                });
            }
            _ => {}
        }
    }

    if macro_def.actions.is_empty() || macro_def.actions.len() > MAX_MACRO_ACTIONS {
        errors.push(ValidationIssue {
            path: "$.actions".into(),
            message: format!("Actions must contain 1 to {MAX_MACRO_ACTIONS} steps"),
        });
    }

    for (i, action) in macro_def.actions.iter().enumerate() {
        let path = format!("$.actions[{i}]");
        if let Err(e) = action.validate_args() {
            errors.push(ValidationIssue {
                path: path.clone(),
                message: e.to_string(),
            });
        }
        match action {
            Action::Done { .. } | Action::Fail { .. } => {
                errors.push(ValidationIssue {
                    path,
                    message: "done/fail are not allowed in macros".into(),
                });
            }
            Action::TapElement { id: Some(_), .. }
            | Action::LongPress { .. }
            | Action::TypeText { id: Some(_), .. }
            | Action::Scroll { id: Some(_), .. } => {
                errors.push(ValidationIssue {
                    path,
                    message: "Per-snapshot node id is not allowed in saved macros".into(),
                });
            }
            Action::OpenApp {
                package: Some(pkg), ..
            } if denylist::is_denylisted(pkg, &cfg.app_denylist) => {
                errors.push(ValidationIssue {
                    path,
                    message: format!("Package \"{pkg}\" is denylisted"),
                });
            }
            _ => {}
        }
    }

    MacroValidation {
        valid: errors.is_empty(),
        errors,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_example_macro_from_schemas() {
        let json = include_str!("../../../../schemas/macro.example.json");
        let res = validate_macro(json, &EngineConfig::default());
        assert!(res.valid, "errors: {:?}", res.errors);
    }

    #[test]
    fn rejects_fast_path_collision_and_node_ids_and_done() {
        let bad = r#"{
            "id": "bad",
            "name": "Bad",
            "enabled": true,
            "aliases": ["go back"],
            "actions": [
                {"function": "tap_element", "args": {"id": 5}},
                {"function": "done", "args": {"summary": "ok"}}
            ]
        }"#;
        let res = validate_macro(bad, &EngineConfig::default());
        assert!(!res.valid);
        assert!(res.errors.len() >= 3);
    }
}
