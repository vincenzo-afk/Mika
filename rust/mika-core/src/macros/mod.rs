//! User-defined deterministic macros (`docs/25-macros-spec.md`).

pub mod engine;

pub use engine::{validate_macro, MacroDef, MacroValidation, OnFailure, ValidationIssue};
