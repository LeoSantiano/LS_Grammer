//! # Writiq engine
//!
//! The on-device writing intelligence shared by every Writiq surface. It is pure Rust with no
//! I/O and no network access, and compiles to native code (Windows, Android, Linux, macOS) and
//! to WebAssembly (browser extension, web app).
//!
//! * [`Engine::check`] — spelling, grammar, punctuation, clarity, style and audience advice,
//!   built on [Harper](https://github.com/Automattic/harper) plus Writiq's own rules.
//! * [`insights::analyze`] — readability, reading time and tone signals.
//! * [`prompts`] — the task library for the optional local language model.
//! * [`factlock::compare`] — verifies that an AI rewrite kept the facts.
//! * [`diff::diff_words`] — turns a rewrite into changes the writer accepts one by one.

pub mod api;
pub mod diff;
mod engine;
pub mod factlock;
pub mod insights;
mod language;
pub mod offsets;
pub mod prompts;
pub mod rules;
mod spelling;
pub mod text;
pub mod types;
mod variety;

pub use engine::{fingerprint, Engine, RuleDescription};
pub use types::*;

/// Version of the engine (reported in diagnostics and "About" screens).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Version of the bundled Harper rule set.
pub fn harper_version() -> &'static str {
    harper_core::core_version()
}
