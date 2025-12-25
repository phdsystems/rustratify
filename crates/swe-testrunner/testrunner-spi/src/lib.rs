//! Test Runner SPI (Service Provider Interface)
//!
//! This crate defines the core interfaces and types for test runner providers
//! following the SEA (Structured Extension Architecture) pattern.
//!
//! The SPI layer contains:
//! - Model types: Data structures shared across the system
//! - Error types: Common error definitions
//! - Provider traits: Interfaces that framework implementations must implement

pub mod errors;
pub mod models;
pub mod traits;

// Re-export all public types for convenience
pub use errors::*;
pub use models::*;
pub use traits::*;

// Re-export rustratify Provider for convenience
pub use rustratify::Provider as RustratifyProvider;
