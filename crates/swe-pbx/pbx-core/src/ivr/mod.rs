//! IVR (Interactive Voice Response) engine.
//!
//! Implements state machine-based IVR menu navigation and input collection.

mod engine;
mod menu;

pub use engine::IvrEngine;
pub use menu::MenuRunner;
