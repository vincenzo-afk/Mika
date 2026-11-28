#![forbid(unsafe_code)]
//! Tool and action schema for Mika (`mika-actions`).
//!
//! Single contract between Needle (tool-calling model), Rust core, macros,
//! and the Kotlin `ActionExecutor`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Scroll direction for `Action::Scroll`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl std::fmt::Display for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Up => f.write_str("up"),
            Self::Down => f.write_str("down"),
            Self::Left => f.write_str("left"),
            Self::Right => f.write_str("right"),
        }
    }
}

/// System toggle target for `Action::SetToggle`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Toggle {
    Wifi,
    Bluetooth,
    Airplane,
    Flashlight,
    Dnd,
    Brightness,
}

impl std::fmt::Display for Toggle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Wifi => f.write_str("Wi-Fi"),
            Self::Bluetooth => f.write_str("Bluetooth"),
            Self::Airplane => f.write_str("Airplane mode"),
            Self::Flashlight => f.write_str("Flashlight"),
            Self::Dnd => f.write_str("Do Not Disturb"),
            Self::Brightness => f.write_str("Brightness"),
        }
    }
}

/// Media transport controls for [`SystemCommand::Media`].
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MediaOp {
    Play,
    Pause,
    Next,
    Previous,
}

/// Volume changes for [`SystemCommand::Volume`].
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum VolumeOp {
    Up,
    Down,
    Mute,
    Unmute,
}

/// Device facts Mika can read out for [`SystemCommand::Tell`].
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InfoKind {
    Time,
    Date,
    Battery,
}

/// Direct phone integrations executed through Android system APIs and intents rather than by
/// tapping the screen: faster and reliable, like a built-in assistant.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum SystemCommand {
    SetAlarm {
        hour: u8,
        minute: u8,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        label: Option<String>,
    },
    SetTimer {
        seconds: u32,
    },
    Media {
        op: MediaOp,
    },
    Volume {
        op: VolumeOp,
    },
    /// "Play X": hands the query to the user's media app.
    PlayMedia {
        query: String,
    },
    Navigate {
        place: String,
    },
    Camera {
        selfie: bool,
    },
    Tell {
        what: InfoKind,
    },
    /// Wi-Fi, Bluetooth, flashlight, DND, airplane: done directly where Android allows it,
    /// otherwise by opening that setting's system panel.
    Toggle {
        setting: Toggle,
        on: bool,
    },
}

impl SystemCommand {
    /// Short human title for steps and the island.
    pub fn title(&self) -> String {
        match self {
            Self::SetAlarm { hour, minute, .. } => format!("Set alarm for {hour:02}:{minute:02}"),
            Self::SetTimer { seconds } => {
                let (m, s) = (seconds / 60, seconds % 60);
                if s == 0 {
                    format!("Set a {m} minute timer")
                } else {
                    format!("Set a {m}m {s}s timer")
                }
            }
            Self::Media { op } => match op {
                MediaOp::Play => "Play".into(),
                MediaOp::Pause => "Pause".into(),
                MediaOp::Next => "Next track".into(),
                MediaOp::Previous => "Previous track".into(),
            },
            Self::Volume { op } => match op {
                VolumeOp::Up => "Volume up".into(),
                VolumeOp::Down => "Volume down".into(),
                VolumeOp::Mute => "Mute".into(),
                VolumeOp::Unmute => "Unmute".into(),
            },
            Self::PlayMedia { query } => format!("Play {query}"),
            Self::Navigate { place } => format!("Navigate to {place}"),
            Self::Camera { selfie: true } => "Take a selfie".into(),
            Self::Camera { selfie: false } => "Open camera".into(),
            Self::Tell { what } => match what {
                InfoKind::Time => "Tell the time".into(),
                InfoKind::Date => "Tell the date".into(),
                InfoKind::Battery => "Tell battery level".into(),
            },
            Self::Toggle { setting, on } => {
                format!("Turn {setting} {}", if *on { "on" } else { "off" })
            }
        }
    }
}

/// Canonical action enum shared across Needle, fast path, macros, and Kotlin executor.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "function", content = "args", rename_all = "snake_case")]
pub enum Action {
    OpenApp {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        package: Option<String>,
    },
    TapElement {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<u16>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    TapXy {
        x: i32,
        y: i32,
    },
    LongPress {
        id: u16,
    },
    TypeText {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<u16>,
        text: String,
        #[serde(default)]
        submit: bool,
    },
    Scroll {
        direction: Direction,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<u16>,
    },
    Swipe {
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        ms: u32,
    },
    Back,
    Home,
    Recents,
    OpenNotifications,
    OpenQuickSettings,
    TakeScreenshot,
    SetToggle {
        setting: Toggle,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        on: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        level: Option<u8>,
    },
    Wait {
        ms: u32,
    },
    ReadScreen,
    Speak {
        text: String,
    },
    AskUser {
        question: String,
    },
    Done {
        summary: String,
    },
    Fail {
        reason: String,
    },
    /// Opens DuckDuckGo results for `query` in the user's browser; Mika itself stays offline.
    WebSearch {
        query: String,
    },
    /// Press-and-hold element `from`, then move it onto element `to` (reorder, drop, slider).
    Drag {
        from: u16,
        to: u16,
    },
    /// Direct phone integration (alarm, timer, media, volume, maps, camera, info, toggles).
    System(SystemCommand),
}

impl Action {
    /// Canonical snake_case function name matching `schemas/tool-call.schema.json`.
    pub fn function_name(&self) -> &'static str {
        match self {
            Self::OpenApp { .. } => "open_app",
            Self::TapElement { .. } => "tap_element",
            Self::TapXy { .. } => "tap_xy",
            Self::LongPress { .. } => "long_press",
            Self::TypeText { .. } => "type_text",
            Self::Scroll { .. } => "scroll",
            Self::Swipe { .. } => "swipe",
            Self::Back => "back",
            Self::Home => "home",
            Self::Recents => "recents",
            Self::OpenNotifications => "open_notifications",
            Self::OpenQuickSettings => "open_quick_settings",
            Self::TakeScreenshot => "take_screenshot",
            Self::SetToggle { .. } => "set_toggle",
            Self::Wait { .. } => "wait",
            Self::ReadScreen => "read_screen",
            Self::Speak { .. } => "speak",
            Self::AskUser { .. } => "ask_user",
            Self::Done { .. } => "done",
            Self::Fail { .. } => "fail",
            Self::WebSearch { .. } => "web_search",
            Self::Drag { .. } => "drag",
            Self::System(_) => "system",
        }
    }

    /// All canonical function names in the schema.
    pub const ALL_FUNCTIONS: &'static [&'static str] = &[
        "open_app",
        "tap_element",
        "tap_xy",
        "long_press",
        "type_text",
        "scroll",
        "swipe",
        "back",
        "home",
        "recents",
        "open_notifications",
        "open_quick_settings",
        "take_screenshot",
        "set_toggle",
        "wait",
        "read_screen",
        "speak",
        "ask_user",
        "done",
        "fail",
        "web_search",
        "drag",
        "system",
    ];

    /// Validates intrinsic argument constraints (independent of screen/policy).
    pub fn validate_args(&self) -> Result<(), ActionValidationError> {
        match self {
            Self::OpenApp { name, package } => {
                if name.as_deref().unwrap_or("").trim().is_empty()
                    && package.as_deref().unwrap_or("").trim().is_empty()
                {
                    return Err(ActionValidationError::InvalidArgs(
                        "open_app requires non-empty name or package".into(),
                    ));
                }
            }
            Self::TapElement { id, text } => {
                if id.is_none() && text.as_deref().unwrap_or("").trim().is_empty() {
                    return Err(ActionValidationError::InvalidArgs(
                        "tap_element requires id or non-empty text".into(),
                    ));
                }
            }
            Self::Swipe { ms, .. } => {
                if !(50..=3000).contains(ms) {
                    return Err(ActionValidationError::InvalidArgs(format!(
                        "swipe ms must be in 50..=3000, got {ms}"
                    )));
                }
            }
            Self::System(SystemCommand::SetAlarm { hour, minute, .. }) => {
                if *hour > 23 || *minute > 59 {
                    return Err(ActionValidationError::InvalidArgs(format!(
                        "alarm time {hour}:{minute} out of range"
                    )));
                }
            }
            Self::System(SystemCommand::SetTimer { seconds }) => {
                if *seconds == 0 || *seconds > 24 * 3600 {
                    return Err(ActionValidationError::InvalidArgs(format!(
                        "timer must be 1 s..24 h, got {seconds} s"
                    )));
                }
            }
            Self::WebSearch { query } => {
                if query.trim().is_empty() {
                    return Err(ActionValidationError::InvalidArgs(
                        "web_search requires a non-empty query".into(),
                    ));
                }
            }
            Self::Wait { ms } => {
                if *ms > 3000 {
                    return Err(ActionValidationError::InvalidArgs(format!(
                        "wait ms must be <= 3000, got {ms}"
                    )));
                }
            }
            Self::SetToggle {
                setting,
                on: _,
                level: Some(lvl),
            } => {
                if *lvl > 100 {
                    return Err(ActionValidationError::InvalidArgs(format!(
                        "set_toggle level must be 0..=100, got {lvl}"
                    )));
                }
                if *setting != Toggle::Brightness {
                    return Err(ActionValidationError::InvalidArgs(
                        "level is only valid for brightness toggle".into(),
                    ));
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Generates a UI-facing step title template per `docs/07-tool-schema.md`.
    pub fn step_title(&self, resolved_label: Option<&str>) -> String {
        match self {
            Self::OpenApp { name, package } => {
                let app = name.as_deref().or(package.as_deref()).unwrap_or("app");
                format!("Open {app}")
            }
            Self::TapElement { text, .. } => {
                let label = resolved_label.or(text.as_deref()).unwrap_or("element");
                format!("Tap \"{label}\"")
            }
            Self::TapXy { x, y } => format!("Tap ({x}, {y})"),
            Self::LongPress { .. } => {
                let label = resolved_label.unwrap_or("element");
                format!("Long press \"{label}\"")
            }
            Self::TypeText { .. } => "Type text".to_string(),
            Self::Scroll { direction, .. } => format!("Scroll {direction}"),
            Self::Swipe { .. } => "Swipe".to_string(),
            Self::Back => "Go back".to_string(),
            Self::Home => "Go home".to_string(),
            Self::Recents => "Open recents".to_string(),
            Self::OpenNotifications => "Open notifications".to_string(),
            Self::OpenQuickSettings => "Open quick settings".to_string(),
            Self::TakeScreenshot => "Take screenshot".to_string(),
            Self::SetToggle { setting, on, level } => match (on, level) {
                (Some(true), _) => format!("Turn {setting} on"),
                (Some(false), _) => format!("Turn {setting} off"),
                (None, Some(lvl)) => format!("Set {setting} to {lvl}%"),
                (None, None) => format!("Toggle {setting}"),
            },
            Self::Wait { ms } => format!("Wait {ms} ms"),
            Self::ReadScreen => "Read screen".to_string(),
            Self::Speak { .. } => "Speak response".to_string(),
            Self::AskUser { question } => format!("Ask: {question}"),
            Self::Done { .. } => "Finish task".to_string(),
            Self::Fail { .. } => "Report failure".to_string(),
            Self::WebSearch { query } => format!("Search the web for \"{query}\""),
            Self::Drag { .. } => {
                let label = resolved_label.unwrap_or("element");
                format!("Drag \"{label}\"")
            }
            Self::System(cmd) => cmd.title(),
        }
    }
}

fn default_confidence() -> f32 {
    1.0
}

/// Top-level tool call emitted by Needle or constructed by fast-path/macros.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct ToolCall {
    #[serde(flatten)]
    pub action: Action,
    #[serde(default = "default_confidence")]
    pub confidence: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl ToolCall {
    /// Creates a new `ToolCall` with default confidence 1.0.
    pub fn new(action: Action) -> Self {
        Self {
            action,
            confidence: 1.0,
            reason: None,
        }
    }

    /// Parses and validates a JSON string into a `ToolCall`.
    pub fn from_json_str(raw: &str) -> Result<Self, ActionValidationError> {
        let tc: Self = serde_json::from_str(raw)?;
        if !(0.0..=1.0).contains(&tc.confidence) || tc.confidence.is_nan() {
            return Err(ActionValidationError::InvalidArgs(format!(
                "confidence must be in 0.0..=1.0, got {}",
                tc.confidence
            )));
        }
        tc.action.validate_args()?;
        Ok(tc)
    }

    /// Generates the JSON Schema for `ToolCall` using `schemars`.
    pub fn json_schema() -> schemars::schema::RootSchema {
        schemars::schema_for!(ToolCall)
    }
}

/// Screen bounding box in pixels.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Bounds {
    pub fn center_x(self) -> i32 {
        (self.left + self.right) / 2
    }

    pub fn center_y(self) -> i32 {
        (self.top + self.bottom) / 2
    }
}

/// Resolved UI node coordinates/identifiers passed to Kotlin `ActionExecutor`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ResolvedNode {
    pub raw_idx: u32,
    pub path: Vec<u16>,
    pub view_id: Option<String>,
    pub bounds: Bounds,
    pub fallback_xy: (i32, i32),
}

/// Concrete, lowered action ready for Kotlin `Actuator::perform`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct LoweredAction {
    pub kind: LoweredActionKind,
    pub step_timeout_ms: u32,
}

/// Lowered action variants with all node IDs and app names resolved.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum LoweredActionKind {
    OpenApp {
        package: String,
    },
    TapNode {
        node: ResolvedNode,
    },
    TapXy {
        x: i32,
        y: i32,
    },
    LongPressNode {
        node: ResolvedNode,
    },
    TypeText {
        node: Option<ResolvedNode>,
        text: String,
        submit: bool,
    },
    Scroll {
        direction: Direction,
        node: Option<ResolvedNode>,
    },
    Swipe {
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        ms: u32,
    },
    /// Direct system integration, executed by the Kotlin `SystemActions`.
    System {
        command: SystemCommand,
    },
    /// Opens a URL with the system browser (ACTION_VIEW); the browser does the networking.
    OpenUrl {
        url: String,
    },
    /// Long-press at the start point, then move to the end point while holding.
    Drag {
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
    },
    Back,
    Home,
    Recents,
    OpenNotifications,
    OpenQuickSettings,
    TakeScreenshot,
    SetToggle {
        setting: Toggle,
        on: Option<bool>,
        level: Option<u8>,
    },
    Wait {
        ms: u32,
    },
}

/// Result returned by Kotlin `Actuator::perform`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum ActionResult {
    Ok,
    NotFound,
    Blocked(String),
    Failed(String),
    Timeout,
}

/// Errors produced when parsing or validating a `ToolCall` / `Action`.
#[derive(Debug, Error)]
pub enum ActionValidationError {
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid action arguments: {0}")]
    InvalidArgs(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trip(tc: &ToolCall) {
        let json = serde_json::to_string(tc).expect("serialize");
        let parsed = ToolCall::from_json_str(&json).expect("deserialize");
        assert_eq!(tc.action, parsed.action);
        assert!((tc.confidence - parsed.confidence).abs() < 1e-6);
        assert_eq!(tc.reason, parsed.reason);
    }

    #[test]
    fn round_trip_open_app_name() {
        round_trip(&ToolCall::new(Action::OpenApp {
            name: Some("Settings".into()),
            package: None,
        }));
    }

    #[test]
    fn round_trip_open_app_package() {
        round_trip(&ToolCall::new(Action::OpenApp {
            name: None,
            package: Some("com.android.settings".into()),
        }));
    }

    #[test]
    fn round_trip_tap_element_id() {
        round_trip(&ToolCall {
            action: Action::TapElement {
                id: Some(13),
                text: None,
            },
            confidence: 0.82,
            reason: Some("Send button".into()),
        });
    }

    #[test]
    fn round_trip_tap_element_text() {
        round_trip(&ToolCall::new(Action::TapElement {
            id: None,
            text: Some("Send".into()),
        }));
    }

    #[test]
    fn round_trip_tap_xy() {
        round_trip(&ToolCall::new(Action::TapXy { x: 540, y: 1200 }));
    }

    #[test]
    fn round_trip_long_press() {
        round_trip(&ToolCall::new(Action::LongPress { id: 7 }));
    }

    #[test]
    fn round_trip_type_text_submit_true() {
        round_trip(&ToolCall::new(Action::TypeText {
            id: Some(4),
            text: "Hello".into(),
            submit: true,
        }));
    }

    #[test]
    fn round_trip_type_text_submit_default() {
        let json = r#"{"function":"type_text","args":{"text":"Hi"}}"#;
        let tc = ToolCall::from_json_str(json).unwrap();
        assert_eq!(
            tc.action,
            Action::TypeText {
                id: None,
                text: "Hi".into(),
                submit: false
            }
        );
    }

    #[test]
    fn round_trip_scroll_all_directions() {
        for dir in [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ] {
            round_trip(&ToolCall::new(Action::Scroll {
                direction: dir,
                id: Some(2),
            }));
        }
    }

    #[test]
    fn round_trip_swipe() {
        round_trip(&ToolCall::new(Action::Swipe {
            x1: 100,
            y1: 800,
            x2: 100,
            y2: 200,
            ms: 300,
        }));
    }

    #[test]
    fn round_trip_back() {
        round_trip(&ToolCall::new(Action::Back));
    }

    #[test]
    fn round_trip_home() {
        round_trip(&ToolCall::new(Action::Home));
    }

    #[test]
    fn round_trip_recents() {
        round_trip(&ToolCall::new(Action::Recents));
    }

    #[test]
    fn round_trip_open_notifications() {
        round_trip(&ToolCall::new(Action::OpenNotifications));
    }

    #[test]
    fn round_trip_open_quick_settings() {
        round_trip(&ToolCall::new(Action::OpenQuickSettings));
    }

    #[test]
    fn round_trip_take_screenshot() {
        round_trip(&ToolCall::new(Action::TakeScreenshot));
    }

    #[test]
    fn round_trip_set_toggle_wifi() {
        round_trip(&ToolCall::new(Action::SetToggle {
            setting: Toggle::Wifi,
            on: Some(true),
            level: None,
        }));
    }

    #[test]
    fn round_trip_set_toggle_brightness() {
        round_trip(&ToolCall::new(Action::SetToggle {
            setting: Toggle::Brightness,
            on: None,
            level: Some(40),
        }));
    }

    #[test]
    fn round_trip_wait() {
        round_trip(&ToolCall::new(Action::Wait { ms: 1500 }));
    }

    #[test]
    fn round_trip_read_screen() {
        round_trip(&ToolCall::new(Action::ReadScreen));
    }

    #[test]
    fn round_trip_speak() {
        round_trip(&ToolCall::new(Action::Speak {
            text: "Done".into(),
        }));
    }

    #[test]
    fn round_trip_ask_user() {
        round_trip(&ToolCall::new(Action::AskUser {
            question: "What message should I send?".into(),
        }));
    }

    #[test]
    fn round_trip_done() {
        round_trip(&ToolCall::new(Action::Done {
            summary: "Opened Settings".into(),
        }));
    }

    #[test]
    fn round_trip_fail() {
        round_trip(&ToolCall::new(Action::Fail {
            reason: "Element not found".into(),
        }));
    }

    #[test]
    fn parse_example_tool_call_json() {
        let raw = include_str!("../../../schemas/tool-call.example.json");
        let tc = ToolCall::from_json_str(raw).unwrap();
        assert_eq!(
            tc.action,
            Action::TapElement {
                id: Some(13),
                text: None
            }
        );
        assert!((tc.confidence - 0.82).abs() < 1e-6);
        assert_eq!(tc.reason.as_deref(), Some("Send button"));
    }

    #[test]
    fn reject_unknown_function() {
        let raw = r#"{"function":"delete_system","args":{}}"#;
        assert!(ToolCall::from_json_str(raw).is_err());
    }

    #[test]
    fn reject_empty_open_app() {
        let raw = r#"{"function":"open_app","args":{}}"#;
        assert!(ToolCall::from_json_str(raw).is_err());
    }

    #[test]
    fn reject_empty_tap_element() {
        let raw = r#"{"function":"tap_element","args":{}}"#;
        assert!(ToolCall::from_json_str(raw).is_err());
    }

    #[test]
    fn reject_wait_over_3000() {
        let raw = r#"{"function":"wait","args":{"ms":5000}}"#;
        assert!(ToolCall::from_json_str(raw).is_err());
    }

    #[test]
    fn reject_swipe_ms_out_of_range() {
        let raw = r#"{"function":"swipe","args":{"x1":0,"y1":0,"x2":10,"y2":10,"ms":10}}"#;
        assert!(ToolCall::from_json_str(raw).is_err());
    }

    #[test]
    fn reject_brightness_over_100() {
        let raw = r#"{"function":"set_toggle","args":{"setting":"brightness","level":150}}"#;
        assert!(ToolCall::from_json_str(raw).is_err());
    }

    #[test]
    fn reject_level_on_wifi_toggle() {
        let raw = r#"{"function":"set_toggle","args":{"setting":"wifi","level":50}}"#;
        assert!(ToolCall::from_json_str(raw).is_err());
    }

    #[test]
    fn reject_confidence_out_of_range() {
        let raw = r#"{"function":"back","confidence":1.5}"#;
        assert!(ToolCall::from_json_str(raw).is_err());
    }

    #[test]
    fn step_titles_match_spec() {
        assert_eq!(
            Action::OpenApp {
                name: Some("Maps".into()),
                package: None
            }
            .step_title(None),
            "Open Maps"
        );
        assert_eq!(
            Action::TapElement {
                id: Some(1),
                text: None
            }
            .step_title(Some("Send")),
            "Tap \"Send\""
        );
        assert_eq!(
            Action::TypeText {
                id: None,
                text: "secret".into(),
                submit: false
            }
            .step_title(None),
            "Type text"
        );
        assert_eq!(
            Action::Scroll {
                direction: Direction::Down,
                id: None
            }
            .step_title(None),
            "Scroll down"
        );
        assert_eq!(
            Action::SetToggle {
                setting: Toggle::Wifi,
                on: Some(true),
                level: None
            }
            .step_title(None),
            "Turn Wi-Fi on"
        );
        assert_eq!(Action::ReadScreen.step_title(None), "Read screen");
        assert_eq!(
            Action::AskUser {
                question: "Which contact?".into()
            }
            .step_title(None),
            "Ask: Which contact?"
        );
    }

    #[test]
    fn schema_sync_with_checked_in_tool_call_schema() {
        let checked_in: serde_json::Value =
            serde_json::from_str(include_str!("../../../schemas/tool-call.schema.json"))
                .expect("valid checked-in schema");
        let one_of = checked_in["oneOf"].as_array().expect("oneOf array");
        let schema_fns: std::collections::BTreeSet<&str> = one_of
            .iter()
            .filter_map(|v| v["properties"]["function"]["const"].as_str())
            .collect();
        let rust_fns: std::collections::BTreeSet<&str> =
            Action::ALL_FUNCTIONS.iter().copied().collect();
        assert_eq!(
            schema_fns, rust_fns,
            "Action variants must match tool-call.schema.json"
        );

        // Also ensure schemars generates a valid schema without panicking.
        let generated = serde_json::to_value(ToolCall::json_schema()).unwrap();
        assert!(generated.is_object());
    }
}
