//! Task Manager Service Provider Interface (SPI)
//!
//! This module defines the SPI layer for task management, including:
//! - Core model types and data structures
//! - Error types and result type aliases
//! - Provider traits for extensibility

pub mod errors;
pub mod models;
pub mod traits;

// Re-export all types from modules
pub use errors::*;
pub use models::*;
pub use traits::*;
