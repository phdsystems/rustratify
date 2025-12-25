//! VCS SPI - Service Provider Interface for VCS implementations
//!
//! This layer defines:
//! - Provider traits (VcsProvider)
//! - Shared models (VcsStatus, Commit, FileDiff, etc.)
//! - Error types (VcsError)
//! - Macros for async wrapper boilerplate reduction

pub mod errors;
pub mod macros;
pub mod models;
pub mod traits;

pub use errors::*;
pub use models::*;
pub use traits::*;
