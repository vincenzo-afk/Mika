//! Trace storage (`docs/04-rust-core.md`, `schemas/trace-event.schema.json`).

pub mod store;

pub use store::{TaskQuery, TraceEvent, TraceKind, TraceStore};
