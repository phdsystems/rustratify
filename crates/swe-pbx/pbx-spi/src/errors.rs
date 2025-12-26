//! Error types for PBX operations.
//!
//! Defines provider-level errors and common error conditions.

use rustboot_error::impl_retryable_error;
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

    /// Resource limit exceeded (rate limited)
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

    /// Get the error code for observability/logging.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotConnected(_) => "PBX_NOT_CONNECTED",
            Self::ConnectionFailed(_) => "PBX_CONNECTION_FAILED",
            Self::AuthenticationFailed(_) => "PBX_AUTH_FAILED",
            Self::CallNotFound(_) => "PBX_CALL_NOT_FOUND",
            Self::ChannelNotFound(_) => "PBX_CHANNEL_NOT_FOUND",
            Self::Timeout(_) => "PBX_TIMEOUT",
            Self::InvalidDestination(_) => "PBX_INVALID_DESTINATION",
            Self::ResourceExhausted(_) => "PBX_RATE_LIMITED",
            Self::ProviderSpecific { .. } => "PBX_PROVIDER_ERROR",
            Self::Network(_) => "PBX_NETWORK_ERROR",
            Self::Configuration(_) => "PBX_CONFIG_ERROR",
            Self::Media(_) => "PBX_MEDIA_ERROR",
            Self::Unsupported(_) => "PBX_UNSUPPORTED",
            Self::Internal(_) => "PBX_INTERNAL_ERROR",
        }
    }
}

// Implement RetryableError trait from rustboot-error
impl_retryable_error! {
    for ProviderError =>
    is_retryable: ProviderError::Timeout(_) | ProviderError::Network(_) | ProviderError::ConnectionFailed(_) | ProviderError::ResourceExhausted(_),
    retry_after: {
        ProviderError::ResourceExhausted(_) => Some(5000), // 5 seconds for rate limits
        ProviderError::Timeout(_) => Some(1000),           // 1 second for timeouts
        ProviderError::Network(_) => Some(2000),           // 2 seconds for network errors
        ProviderError::ConnectionFailed(_) => Some(3000),  // 3 seconds for connection failures
    }
}

/// Result type for provider operations.
pub type ProviderResult<T> = Result<T, ProviderError>;

#[cfg(test)]
mod tests {
    use super::*;
    use rustboot_error::RetryableError;

    #[test]
    fn test_error_retryable() {
        assert!(ProviderError::Timeout("test".into()).is_retryable());
        assert!(ProviderError::Network("test".into()).is_retryable());
        assert!(ProviderError::ConnectionFailed("test".into()).is_retryable());
        assert!(ProviderError::ResourceExhausted("test".into()).is_retryable());
        assert!(!ProviderError::CallNotFound("test".into()).is_retryable());
    }

    #[test]
    fn test_retry_after() {
        assert_eq!(
            ProviderError::ResourceExhausted("test".into()).retry_after_ms(),
            Some(5000)
        );
        assert_eq!(
            ProviderError::Timeout("test".into()).retry_after_ms(),
            Some(1000)
        );
        assert_eq!(
            ProviderError::CallNotFound("test".into()).retry_after_ms(),
            None
        );
    }

    #[test]
    fn test_error_client() {
        assert!(ProviderError::InvalidDestination("test".into()).is_client_error());
        assert!(!ProviderError::Timeout("test".into()).is_client_error());
    }

    #[test]
    fn test_error_codes() {
        assert_eq!(ProviderError::Timeout("test".into()).code(), "PBX_TIMEOUT");
        assert_eq!(
            ProviderError::CallNotFound("test".into()).code(),
            "PBX_CALL_NOT_FOUND"
        );
        assert_eq!(
            ProviderError::ResourceExhausted("test".into()).code(),
            "PBX_RATE_LIMITED"
        );
    }
}
