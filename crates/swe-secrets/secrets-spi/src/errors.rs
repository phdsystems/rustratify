//! Error types for the secrets module

use rustboot_error::RetryableError;
use thiserror::Error;

/// Result type for secrets operations
pub type SecretsResult<T> = Result<T, SecretsError>;

/// Errors that can occur during secrets operations
#[derive(Debug, Error)]
pub enum SecretsError {
    /// Secret was not found in any provider
    #[error("Secret not found: {0}")]
    NotFound(String),

    /// Provider is not properly configured
    #[error("Provider not configured: {0}")]
    ProviderNotConfigured(String),

    /// Access to the secret was denied
    #[error("Access denied: {0}")]
    AccessDenied(String),

    /// Secret has expired
    #[error("Secret expired: {0}")]
    Expired(String),

    /// Network error while fetching secret
    #[error("Network error: {0}")]
    Network(String),

    /// Error parsing secret data
    #[error("Parse error: {0}")]
    Parse(String),

    /// Invalid secret key
    #[error("Invalid key: {0}")]
    InvalidKey(String),

    /// IO error
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Configuration error
    #[error("Configuration error: {0}")]
    Config(String),

    /// Secret already exists (for create operations)
    #[error("Secret already exists: {0}")]
    AlreadyExists(String),

    /// Provider doesn't support write operations
    #[error("Write not supported: {0}")]
    WriteNotSupported(String),

    /// No writable providers configured
    #[error("No writable providers available")]
    NoWritableProviders,

    /// Failed to persist secret to storage
    #[error("Persistence failed: {0}")]
    PersistenceFailed(String),

    /// Provider-specific error
    #[error("Provider error: {0}")]
    ProviderError(String),
}

impl RetryableError for SecretsError {
    fn is_retryable(&self) -> bool {
        matches!(self, SecretsError::Network(_))
    }

    fn retry_after_ms(&self) -> Option<u64> {
        match self {
            SecretsError::Network(_) => Some(1000), // 1 second default
            _ => None,
        }
    }
}
