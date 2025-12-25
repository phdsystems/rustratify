use rustboot_error::RetryableError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LlmError {
    #[error("Configuration error: {0}")]
    Configuration(String),

    #[error("Provider not found: {0}")]
    ProviderNotFound(String),

    #[error("Model not found: {0}")]
    ModelNotFound(String),

    #[error("Authentication failed: {0}")]
    AuthenticationFailed(String),

    #[error("Rate limited{}", match .retry_after_ms {
        Some(ms) => format!(" (retry after {}ms)", ms),
        None => String::new(),
    })]
    RateLimited { retry_after_ms: Option<u64> },

    #[error("Context length exceeded: used {used} tokens, max {max} tokens")]
    ContextLengthExceeded { used: u32, max: u32 },

    #[error("Content filtered: {0}")]
    ContentFiltered(String),

    #[error("Invalid request: {0}")]
    InvalidRequest(String),

    #[error("Network error: {0}")]
    NetworkError(String),

    #[error("Stream error: {0}")]
    StreamError(String),

    #[error("Timeout after {0}ms")]
    Timeout(u64),

    #[error("Provider error ({provider}): {message}")]
    ProviderError { provider: String, message: String },

    #[error("Serialization error: {0}")]
    SerializationError(String),

    #[error(transparent)]
    IoError(#[from] std::io::Error),
}

impl RetryableError for LlmError {
    fn is_retryable(&self) -> bool {
        matches!(
            self,
            LlmError::RateLimited { .. }
                | LlmError::NetworkError(_)
                | LlmError::Timeout(_)
        )
    }

    fn retry_after_ms(&self) -> Option<u64> {
        match self {
            LlmError::RateLimited { retry_after_ms } => *retry_after_ms,
            LlmError::NetworkError(_) => Some(1000), // 1 second default
            LlmError::Timeout(ms) => Some(*ms),       // Use timeout value as retry delay
            _ => None,
        }
    }
}

pub type LlmResult<T> = Result<T, LlmError>;
