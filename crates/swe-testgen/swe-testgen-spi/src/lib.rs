//! Service Provider Interface for SWE TestGen.
//!
//! This crate defines the foundation types and traits that providers implement.
//! Following the SEA pattern, SPI contains:
//! - Models: Shared data types used across layers
//! - Errors: Error types for the domain
//! - Traits: Provider interfaces for extensibility
//!
//! Internal use only - depend on the facade crate instead.

pub mod models;
pub mod errors;
pub mod traits;

// Re-export everything for convenience
pub use models::*;
pub use errors::*;
pub use traits::*;
