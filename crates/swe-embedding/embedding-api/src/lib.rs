//! Embedding API - Consumer-facing service trait
//!
//! This layer defines:
//! - Service traits (EmbeddingService)
//! - Re-exports shared types from SPI

pub mod traits;

pub use traits::*;

// Re-export shared types from SPI for consumer convenience
pub use embedding_spi::{
    ConfigError, Embedding, EmbeddingAppConfig, EmbeddingConfig, EmbeddingError, EmbeddingInput,
    EmbeddingModel, EmbeddingProviderConfig, EmbeddingRequest, EmbeddingResponse, EmbeddingResult,
    EmbeddingUsage, ProviderSpec, ProvidersConfig,
};

// Re-export keys module
pub use embedding_spi::keys;
