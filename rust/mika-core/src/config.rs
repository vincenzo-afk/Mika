//! Engine configuration matching `schemas/engine-config.schema.json`.

use serde::{Deserialize, Serialize};

use crate::state::ConfirmCategory;

/// When to capture screenshots and invoke Mirage vision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VisionMode {
    Auto,
    Always,
    Never,
}

/// Preferred compute backend for Cactus models.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackendPref {
    Auto,
    Gpu,
    Cpu,
}

/// Per-category confirmation preferences.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfirmPrefs {
    pub send: bool,
    pub payment: bool,
    pub delete: bool,
    pub uninstall: bool,
    pub password: bool,
    pub permission: bool,
    pub public_post: bool,
    pub financial_app: bool,
}

impl Default for ConfirmPrefs {
    fn default() -> Self {
        Self {
            send: true,
            payment: true,
            delete: true,
            uninstall: true,
            password: true,
            permission: true,
            public_post: true,
            financial_app: true,
        }
    }
}

impl ConfirmPrefs {
    pub fn requires(&self, cat: ConfirmCategory) -> bool {
        match cat {
            ConfirmCategory::Send => self.send,
            ConfirmCategory::Payment => self.payment,
            ConfirmCategory::Delete => self.delete,
            ConfirmCategory::Uninstall => self.uninstall,
            ConfirmCategory::Password => self.password,
            ConfirmCategory::Permission => self.permission,
            ConfirmCategory::PublicPost => self.public_post,
            ConfirmCategory::FinancialApp => self.financial_app,
        }
    }
}

fn default_locked_categories() -> Vec<ConfirmCategory> {
    vec![
        ConfirmCategory::Payment,
        ConfirmCategory::Uninstall,
        ConfirmCategory::Password,
        ConfirmCategory::Permission,
        ConfirmCategory::FinancialApp,
    ]
}

/// Complete engine configuration (`docs/04` §6 + `schemas/engine-config.schema.json`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EngineConfig {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub models_dir: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub traces_dir: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub macros_dir: String,

    // Voice
    pub wake_enabled: bool,
    pub wake_sensitivity: f32,
    pub wake_phrase: String,
    pub spoken_responses: bool,
    pub earcon: bool,

    // AI
    pub vision_mode: VisionMode,
    pub judge_enabled: bool,
    pub judge_threshold: f32,
    pub backend_pref: BackendPref,
    pub lazy_load_models: bool,

    // Automation
    pub max_steps: u32,
    pub step_timeout_ms: u32,
    pub task_timeout_ms: u32,
    pub confirmation_timeout_ms: u32,
    pub loop_detection: bool,
    pub retry_max: u32,

    // Safety
    pub confirm: ConfirmPrefs,
    pub locked_categories: Vec<ConfirmCategory>,
    pub app_denylist: Vec<String>,

    // Privacy
    pub trace_enabled: bool,
    pub trace_retention_days: u32,
    pub redact_text: bool,
    pub debug_logging: bool,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            models_dir: String::new(),
            traces_dir: String::new(),
            macros_dir: String::new(),
            wake_enabled: true,
            wake_sensitivity: 0.5,
            wake_phrase: "hey mika".to_string(),
            spoken_responses: true,
            earcon: true,
            vision_mode: VisionMode::Auto,
            judge_enabled: false,
            judge_threshold: 0.6,
            backend_pref: BackendPref::Auto,
            lazy_load_models: false,
            max_steps: 15,
            step_timeout_ms: 8000,
            task_timeout_ms: 90000,
            confirmation_timeout_ms: 30000,
            loop_detection: true,
            retry_max: 1,
            confirm: ConfirmPrefs::default(),
            locked_categories: default_locked_categories(),
            app_denylist: Vec::new(),
            trace_enabled: true,
            trace_retention_days: 30,
            redact_text: true,
            debug_logging: false,
        }
    }
}

/// Result of `MikaEngine::update_config`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigApplyResult {
    pub applied: Vec<String>,
    pub requires_restart: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_matches_schema_defaults() {
        let schema: serde_json::Value =
            serde_json::from_str(include_str!("../../../schemas/engine-config.schema.json"))
                .expect("valid schema");
        let cfg_val = serde_json::to_value(EngineConfig::default()).expect("serialize default");
        let props = schema["properties"].as_object().expect("properties");

        for (key, prop) in props {
            if let Some(schema_default) = prop.get("default") {
                if let (Some(a), Some(b)) = (cfg_val[key].as_f64(), schema_default.as_f64()) {
                    assert!(
                        (a - b).abs() < 1e-6,
                        "mismatch for default of `{key}`: {a} vs {b}"
                    );
                } else {
                    assert_eq!(
                        &cfg_val[key], schema_default,
                        "mismatch for default of `{key}`"
                    );
                }
            }
        }

        let confirm_props = props["confirm"]["properties"].as_object().unwrap();
        for (key, prop) in confirm_props {
            if let Some(schema_default) = prop.get("default") {
                assert_eq!(
                    &cfg_val["confirm"][key], schema_default,
                    "mismatch for confirm.`{key}`"
                );
            }
        }
    }
}
