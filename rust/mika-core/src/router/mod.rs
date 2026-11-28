//! Command normalization and deterministic routing (`docs/10-execution-loop.md`).

pub mod fast;
pub mod normalize;
pub mod system;

pub use fast::{route_command, Route};
pub use normalize::normalize;
