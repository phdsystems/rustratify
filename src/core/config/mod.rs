//! Configuration module (L4: Core).
//!
//! This module provides configuration traits and default implementations.

pub mod default;
pub mod traits;

// Re-export configuration types
pub use default::DefaultConfig;
pub use traits::{Config, ConfigBuilder, FileConfig, MergeableConfig};
