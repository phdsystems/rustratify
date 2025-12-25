//! Embedding SPI - Service Provider Interface for embedding backends
//!
//! This layer defines:
//! - Provider traits (EmbeddingProvider)
//! - Shared models (Embedding, EmbeddingResponse, EmbeddingUsage, etc.)
//! - Error types (EmbeddingError)
//! - Configuration types (EmbeddingProviderConfig, ProviderSpec, etc.)
//! - API key constants

pub mod config;
pub mod errors;
pub mod keys;
pub mod models;
pub mod traits;

pub use config::*;
pub use errors::*;
pub use keys::ALL_KEYS;
pub use models::*;
pub use traits::*;

// Re-export RetryableError trait from rustboot-error
pub use rustboot_error::RetryableError;
