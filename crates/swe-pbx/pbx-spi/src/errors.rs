//! Error types for PBX operations.
//!
//! Defines provider-level errors and common error conditions.

use thiserror::Error;

/// Errors that can occur at the provider level.
#[derive(Error, Debug)]
pub enum ProviderError {
    /// Provider is not connected
    #[error("Provider not connected: {0}")]
    NotConnected(String),

    /// Connection to provider failed
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),

    /// Authentication with provider failed
    #[error("Authentication failed: {0}")]
    AuthenticationFailed(String),

    /// Call not found
    #[error("Call not found: {0}")]
    CallNotFound(String),

    /// Channel not found
    #[error("Channel not found: {0}")]
    ChannelNotFound(String),

    /// Operation timed out
    #[error("Operation timed out: {0}")]
    Timeout(String),

    /// Invalid destination address
    #[error("Invalid destination: {0}")]
    InvalidDestination(String),

    /// Resource limit exceeded
    #[error("Resource limit exceeded: {0}")]
    ResourceExhausted(String),

    /// Provider-specific error
    #[error("Provider error: {message}")]
    ProviderSpecific {
        provider: String,
        code: Option<String>,
        message: String,
    },

    /// Network or transport error
    #[error("Network error: {0}")]
    Network(String),

    /// Configuration error
    #[error("Configuration error: {0}")]
    Configuration(String),

    /// Audio/media error
    #[error("Media error: {0}")]
    Media(String),

    /// Unsupported operation
    #[error("Unsupported operation: {0}")]
    Unsupported(String),

    /// Internal provider error
    #[error("Internal error: {0}")]
    Internal(String),
}

impl ProviderError {
    /// Create a provider-specific error.
    pub fn provider_specific(
        provider: impl Into<String>,
        code: Option<String>,
        message: impl Into<String>,
    ) -> Self {
        Self::ProviderSpecific {
            provider: provider.into(),
            code,
            message: message.into(),
        }
    }

    /// Check if error is retryable.
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            Self::Timeout(_)
                | Self::Network(_)
                | Self::ConnectionFailed(_)
                | Self::ResourceExhausted(_)
        )
    }

    /// Check if error is due to invalid input.
    pub fn is_client_error(&self) -> bool {
        matches!(
            self,
            Self::InvalidDestination(_)
                | Self::CallNotFound(_)
                | Self::ChannelNotFound(_)
                | Self::Configuration(_)
        )
    }
}

/// Result type for provider operations.
pub type ProviderResult<T> = Result<T, ProviderError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_retryable() {
        assert!(ProviderError::Timeout("test".into()).is_retryable());
        assert!(ProviderError::Network("test".into()).is_retryable());
        assert!(!ProviderError::CallNotFound("test".into()).is_retryable());
    }

    #[test]
    fn test_error_client() {
        assert!(ProviderError::InvalidDestination("test".into()).is_client_error());
        assert!(!ProviderError::Timeout("test".into()).is_client_error());
    }
}
