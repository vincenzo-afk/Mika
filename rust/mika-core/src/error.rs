//! Stable error codes and `MikaError` matching `docs/27-error-catalog.md`.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Stable numeric error codes shared with Kotlin over UniFFI.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ErrorCode {
    ModelMissing = 1001,
    ModelChecksumMismatch = 1002,
    ModelLoadFailed = 1003,
    BackendUnavailable = 1004,
    ModelInferFailed = 1005,
    PlanParseError = 1006,

    A11yNotConnected = 2001,
    A11yRestricted = 2002,
    NoWindow = 2003,
    SecureWindow = 2004,
    ElementNotFound = 2005,
    ActionFailed = 2006,

    MicPermission = 3001,
    MicInUse = 3002,
    SpeechNotRecognized = 3003,
    NoTtsVoice = 3004,

    PolicyBlocked = 4001,
    Denylisted = 4002,
    UserRejected = 4003,
    ConfirmTimeout = 4004,
    Cancelled = 4005,

    StepLimit = 5001,
    StepTimeout = 5002,
    TaskTimeout = 5003,
    LoopDetected = 5004,

    ProcessDied = 6001,
    FfiVersionMismatch = 6002,
    NativeLibMissing = 6003,
    Internal = 6004,

    MacroInvalid = 7001,
    ModeUnsupported = 7002,
}

/// Metadata entry for one `ErrorCode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ErrorCatalogEntry {
    pub code: ErrorCode,
    pub id: &'static str,
    pub numeric: u32,
    pub title: &'static str,
    pub user_message: &'static str,
    pub recovery: &'static str,
    pub speech: Option<&'static str>,
}

impl ErrorCode {
    /// Complete list of all error codes in `docs/27-error-catalog.md`.
    pub const ALL: &'static [ErrorCode] = &[
        Self::ModelMissing,
        Self::ModelChecksumMismatch,
        Self::ModelLoadFailed,
        Self::BackendUnavailable,
        Self::ModelInferFailed,
        Self::PlanParseError,
        Self::A11yNotConnected,
        Self::A11yRestricted,
        Self::NoWindow,
        Self::SecureWindow,
        Self::ElementNotFound,
        Self::ActionFailed,
        Self::MicPermission,
        Self::MicInUse,
        Self::SpeechNotRecognized,
        Self::NoTtsVoice,
        Self::PolicyBlocked,
        Self::Denylisted,
        Self::UserRejected,
        Self::ConfirmTimeout,
        Self::Cancelled,
        Self::StepLimit,
        Self::StepTimeout,
        Self::TaskTimeout,
        Self::LoopDetected,
        Self::ProcessDied,
        Self::FfiVersionMismatch,
        Self::NativeLibMissing,
        Self::Internal,
        Self::MacroInvalid,
        Self::ModeUnsupported,
    ];

    /// Returns the numeric code (`E1001` -> `1001`).
    pub const fn as_u32(self) -> u32 {
        self as u32
    }

    /// Returns the catalog entry for this error code.
    pub const fn catalog(self) -> ErrorCatalogEntry {
        match self {
            Self::ModelMissing => ErrorCatalogEntry {
                code: self,
                id: "E1001",
                numeric: 1001,
                title: "Model missing",
                user_message: "A required model isn't installed.",
                recovery: "S22 import",
                speech: Some("A model is missing."),
            },
            Self::ModelChecksumMismatch => ErrorCatalogEntry {
                code: self,
                id: "E1002",
                numeric: 1002,
                title: "Model file invalid",
                user_message: "The file doesn't match the expected checksum.",
                recovery: "Reimport correct file",
                speech: None,
            },
            Self::ModelLoadFailed => ErrorCatalogEntry {
                code: self,
                id: "E1003",
                numeric: 1003,
                title: "Model failed to load",
                user_message: "The model couldn't start on this device.",
                recovery: "Verify; switch backend to CPU",
                speech: Some("A model failed to load."),
            },
            Self::BackendUnavailable => ErrorCatalogEntry {
                code: self,
                id: "E1004",
                numeric: 1004,
                title: "Backend unavailable",
                user_message: "GPU acceleration isn't available.",
                recovery: "Use CPU backend",
                speech: None,
            },
            Self::ModelInferFailed => ErrorCatalogEntry {
                code: self,
                id: "E1005",
                numeric: 1005,
                title: "Model error",
                user_message: "The model failed while working.",
                recovery: "Try again; see S32",
                speech: Some("I hit a model error."),
            },
            Self::PlanParseError => ErrorCatalogEntry {
                code: self,
                id: "E1006",
                numeric: 1006,
                title: "Couldn't understand the plan",
                user_message: "The model returned an unusable response.",
                recovery: "Rephrase command",
                speech: Some("I couldn't work that out."),
            },
            Self::A11yNotConnected => ErrorCatalogEntry {
                code: self,
                id: "E2001",
                numeric: 2001,
                title: "Accessibility off",
                user_message: "Mika can't see or control the screen.",
                recovery: "S24 fix",
                speech: Some("Accessibility is off."),
            },
            Self::A11yRestricted => ErrorCatalogEntry {
                code: self,
                id: "E2002",
                numeric: 2002,
                title: "Restricted by Android",
                user_message: "Android is limiting Accessibility access.",
                recovery: "S24 explanation; Deterministic mode",
                speech: None,
            },
            Self::NoWindow => ErrorCatalogEntry {
                code: self,
                id: "E2003",
                numeric: 2003,
                title: "Screen unavailable",
                user_message: "Mika couldn't read the screen.",
                recovery: "Retry; S37",
                speech: Some("I can't read this screen."),
            },
            Self::SecureWindow => ErrorCatalogEntry {
                code: self,
                id: "E2004",
                numeric: 2004,
                title: "Protected screen",
                user_message: "This screen blocks screenshots.",
                recovery: "Use tree only",
                speech: Some("This screen is protected."),
            },
            Self::ElementNotFound => ErrorCatalogEntry {
                code: self,
                id: "E2005",
                numeric: 2005,
                title: "Element not found",
                user_message: "The target wasn't on screen.",
                recovery: "Retry/rephrase",
                speech: Some("I couldn't find that."),
            },
            Self::ActionFailed => ErrorCatalogEntry {
                code: self,
                id: "E2006",
                numeric: 2006,
                title: "Action failed",
                user_message: "Android didn't perform the action.",
                recovery: "Retry",
                speech: Some("That didn't work."),
            },
            Self::MicPermission => ErrorCatalogEntry {
                code: self,
                id: "E3001",
                numeric: 3001,
                title: "Microphone needed",
                user_message: "Allow microphone access.",
                recovery: "S05",
                speech: Some("I need the microphone."),
            },
            Self::MicInUse => ErrorCatalogEntry {
                code: self,
                id: "E3002",
                numeric: 3002,
                title: "Microphone busy",
                user_message: "Another app is using the microphone.",
                recovery: "Close other app",
                speech: None,
            },
            Self::SpeechNotRecognized => ErrorCatalogEntry {
                code: self,
                id: "E3003",
                numeric: 3003,
                title: "Didn't catch that",
                user_message: "I couldn't understand the audio.",
                recovery: "Speak again",
                speech: Some("I didn't catch that."),
            },
            Self::NoTtsVoice => ErrorCatalogEntry {
                code: self,
                id: "E3004",
                numeric: 3004,
                title: "No offline voice",
                user_message: "No offline speech voice is installed.",
                recovery: "TTS settings",
                speech: None,
            },
            Self::PolicyBlocked => ErrorCatalogEntry {
                code: self,
                id: "E4001",
                numeric: 4001,
                title: "Blocked for safety",
                user_message: "This action isn't allowed.",
                recovery: "None",
                speech: Some("I can't do that."),
            },
            Self::Denylisted => ErrorCatalogEntry {
                code: self,
                id: "E4002",
                numeric: 4002,
                title: "App restricted",
                user_message: "This app is on the restricted list.",
                recovery: "S25",
                speech: Some("That app is restricted."),
            },
            Self::UserRejected => ErrorCatalogEntry {
                code: self,
                id: "E4003",
                numeric: 4003,
                title: "Cancelled",
                user_message: "You rejected the action.",
                recovery: "None",
                speech: Some("Cancelled."),
            },
            Self::ConfirmTimeout => ErrorCatalogEntry {
                code: self,
                id: "E4004",
                numeric: 4004,
                title: "Approval timed out",
                user_message: "No answer was given.",
                recovery: "Try again",
                speech: Some("Cancelled."),
            },
            Self::Cancelled => ErrorCatalogEntry {
                code: self,
                id: "E4005",
                numeric: 4005,
                title: "Stopped",
                user_message: "Task stopped.",
                recovery: "None",
                speech: Some("Stopped."),
            },
            Self::StepLimit => ErrorCatalogEntry {
                code: self,
                id: "E5001",
                numeric: 5001,
                title: "Too many steps",
                user_message: "Reached the step limit.",
                recovery: "S30",
                speech: Some("That's taking too many steps."),
            },
            Self::StepTimeout => ErrorCatalogEntry {
                code: self,
                id: "E5002",
                numeric: 5002,
                title: "Step timed out",
                user_message: "A step took too long.",
                recovery: "Retry",
                speech: Some("That timed out."),
            },
            Self::TaskTimeout => ErrorCatalogEntry {
                code: self,
                id: "E5003",
                numeric: 5003,
                title: "Task timed out",
                user_message: "The task took too long.",
                recovery: "S30",
                speech: Some("That took too long."),
            },
            Self::LoopDetected => ErrorCatalogEntry {
                code: self,
                id: "E5004",
                numeric: 5004,
                title: "Stuck in a loop",
                user_message: "Mika repeated the same action.",
                recovery: "Rephrase",
                speech: Some("I got stuck."),
            },
            Self::ProcessDied => ErrorCatalogEntry {
                code: self,
                id: "E6001",
                numeric: 6001,
                title: "Mika restarted",
                user_message: "The app restarted during a task.",
                recovery: "Retry",
                speech: None,
            },
            Self::FfiVersionMismatch => ErrorCatalogEntry {
                code: self,
                id: "E6002",
                numeric: 6002,
                title: "Update needed",
                user_message: "App and engine versions differ.",
                recovery: "Reinstall",
                speech: None,
            },
            Self::NativeLibMissing => ErrorCatalogEntry {
                code: self,
                id: "E6003",
                numeric: 6003,
                title: "Engine not found",
                user_message: "Native library missing.",
                recovery: "Reinstall",
                speech: None,
            },
            Self::Internal => ErrorCatalogEntry {
                code: self,
                id: "E6004",
                numeric: 6004,
                title: "Internal error",
                user_message: "Something unexpected happened.",
                recovery: "Export report (S32)",
                speech: Some("Something went wrong."),
            },
            Self::MacroInvalid => ErrorCatalogEntry {
                code: self,
                id: "E7001",
                numeric: 7001,
                title: "Macro invalid",
                user_message: "The macro has errors.",
                recovery: "S35",
                speech: None,
            },
            Self::ModeUnsupported => ErrorCatalogEntry {
                code: self,
                id: "E7002",
                numeric: 7002,
                title: "Not available in this mode",
                user_message: "Needs Full mode.",
                recovery: "S24",
                speech: Some("That needs full mode."),
            },
        }
    }
}

/// Top-level error returned by `MikaEngine`.
#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[error("[{code:?}] {message}")]
pub struct MikaError {
    pub code: ErrorCode,
    pub message: String,
}

impl MikaError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_error_code_has_unique_numeric_and_catalog_entry() {
        let mut nums = HashSet::new();
        let mut ids = HashSet::new();
        for &code in ErrorCode::ALL {
            let entry = code.catalog();
            assert_eq!(entry.code, code);
            assert_eq!(entry.numeric, code.as_u32());
            assert!(nums.insert(entry.numeric), "duplicate numeric code");
            assert!(ids.insert(entry.id), "duplicate id");
            assert!(!entry.title.is_empty());
            assert!(!entry.user_message.is_empty());
            assert!(!entry.recovery.is_empty());
        }
        assert_eq!(ErrorCode::ALL.len(), 31);
    }
}
