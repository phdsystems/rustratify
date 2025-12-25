//! Embedding error types

use thiserror::Error;

/// Result type for embedding operations
pub type EmbeddingResult<T> = Result<T, EmbeddingError>;

/// Errors that can occur during embedding generation
#[derive(Debug, Error)]
pub enum EmbeddingError {
    /// Configuration error
    #[error("Configuration error: {0}")]
    Configuration(String),

    /// Provider not found
    #[error("Provider not found: {0}")]
    ProviderNotFound(String),

    /// Model not found
    #[error("Model not found: {0}")]
    ModelNotFound(String),

    /// Authentication failed
    #[error("Authentication failed: {0}")]
    AuthenticationFailed(String),

    /// Rate limited by the provider
    #[error("Rate limited{}", .retry_after_ms.map(|ms| format!(" (retry after {}ms)", ms)).unwrap_or_default())]
    RateLimited {
        /// Optional time to wait before retrying in milliseconds
        retry_after_ms: Option<u64>,
    },

    /// Invalid input provided
    #[error("Invalid input: {0}")]
    InvalidInput(String),

    /// Dimension mismatch between expected and actual
    #[error("Dimension mismatch: expected {expected}, got {got}")]
    DimensionMismatch {
        /// Expected dimension size
        expected: usize,
        /// Actual dimension size received
        got: usize,
    },

    /// Network error occurred
    #[error("Network error: {0}")]
    NetworkError(String),

    /// Request timeout
    #[error("Request timed out after {0}ms")]
    Timeout(u64),

    /// Provider-specific error
    #[error("Provider error from {provider}: {message}")]
    ProviderError {
        /// Name of the provider
        provider: String,
        /// Error message from the provider
        message: String,
    },

    /// Serialization or deserialization error
    #[error("Serialization error: {0}")]
    SerializationError(String),
}

impl EmbeddingError {
    /// Check if the error is retryable
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            EmbeddingError::RateLimited { .. }
                | EmbeddingError::NetworkError(_)
                | EmbeddingError::Timeout(_)
        )
    }

    /// Get the suggested retry delay in milliseconds, if applicable
    pub fn retry_after_ms(&self) -> Option<u64> {
        match self {
            EmbeddingError::RateLimited { retry_after_ms } => *retry_after_ms,
            EmbeddingError::NetworkError(_) => Some(1000), // 1 second default
            EmbeddingError::Timeout(_) => Some(2000),      // 2 seconds default
            _ => None,
        }
    }
}
