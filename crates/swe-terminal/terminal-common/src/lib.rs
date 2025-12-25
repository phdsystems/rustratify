//! Terminal Common - Shared types, configuration, and errors for swe-terminal
//!
//! This is Layer 1 (L1) of the SEA pattern implementation.

mod config;
mod error;
mod event;
mod settings;
mod types;

pub use config::*;
pub use error::*;
pub use event::*;
pub use settings::*;
pub use types::*;
