//! Safety policy engine: denylist, sensitive categories, redaction, validation.

pub mod categories;
pub mod denylist;
pub mod redact;
pub mod validate;

pub use redact::redact_text_for_trace;
pub use validate::{validate_action, Decision, PolicyContext};
