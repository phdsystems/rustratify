//! API Layer (L3) - Consumer Contracts
//!
//! This layer defines the public contracts and interfaces for consumers.
//! Currently minimal, but can be extended with request/response types.
//!
//! Dependencies: common

// Re-export common types that are part of the public API
pub use crate::common::{ApiResponse, ProcessingResult, ProcessorInfo};
