//! Terminal SPI - Service Provider Interface for execution environments
//!
//! This is Layer 1 (L1) of the SEA pattern implementation.
//! Provides the `ExecutionEnvironment` trait that backends must implement,
//! along with shared types used by both providers and consumers.

// Explicit type-kind modules
pub mod config;
pub mod errors;
pub mod events;
pub mod models;
pub mod settings;
pub mod traits;

// Re-export all types for convenience
pub use config::*;
pub use errors::*;
pub use events::*;
pub use models::*;
pub use settings::*;
pub use traits::*;
