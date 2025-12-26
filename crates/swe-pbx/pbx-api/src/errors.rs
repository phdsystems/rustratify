//! Consumer-facing error types.
//!
//! Wraps provider errors with additional context for API consumers.

use pbx_spi::{ProviderError, RetryableError};
use thiserror::Error;

/// Errors returned by PBX service operations.
#[derive(Error, Debug)]
pub enum PbxError {
    /// Call operation failed
    #[error("Call failed: {0}")]
    CallFailed(String),

    /// No provider available
    #[error("No provider available")]
    NoProvider,

    /// Provider not connected
    #[error("Provider not connected: {0}")]
    NotConnected(String),

    /// Call not found
    #[error("Call not found: {0}")]
    CallNotFound(String),

    /// IVR operation failed
    #[error("IVR error: {0}")]
    IvrError(String),

    /// Input validation failed
    #[error("Invalid input: {0}")]
    InvalidInput(String),

    /// Operation timed out
    #[error("Operation timed out")]
    Timeout,

    /// User cancelled operation
    #[error("User cancelled")]
    Cancelled,

    /// Configuration error
    #[error("Configuration error: {0}")]
    Configuration(String),

    /// Provider error (wrapped)
    #[error("Provider error: {0}")]
    Provider(#[from] ProviderError),
}

impl PbxError {
    /// Check if error is retryable.
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Timeout | Self::NotConnected(_) => true,
            Self::Provider(e) => e.is_retryable(),
            _ => false,
        }
    }
}

/// Result type for PBX service operations.
pub type PbxResult<T> = Result<T, PbxError>;

/// Errors specific to IVR operations.
#[derive(Error, Debug)]
pub enum IvrError {
    /// Invalid menu configuration
    #[error("Invalid menu: {0}")]
    InvalidMenu(String),

    /// Maximum retries exceeded
    #[error("Maximum retries exceeded")]
    MaxRetriesExceeded,

    /// No input received within timeout
    #[error("Input timeout")]
    InputTimeout,

    /// Invalid input from user
    #[error("Invalid input: {0}")]
    InvalidInput(String),

    /// Menu navigation error
    #[error("Navigation error: {0}")]
    NavigationError(String),

    /// Prompt playback failed
    #[error("Prompt playback failed: {0}")]
    PromptFailed(String),

    /// Call ended during IVR
    #[error("Call ended")]
    CallEnded,
}

impl From<IvrError> for PbxError {
    fn from(err: IvrError) -> Self {
        PbxError::IvrError(err.to_string())
    }
}

/// Result type for IVR operations.
pub type IvrResult<T> = Result<T, IvrError>;
