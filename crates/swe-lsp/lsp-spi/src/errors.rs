//! Error types for LSP

use rustboot_error::RetryableError;
use thiserror::Error;

/// LSP error types
#[derive(Error, Debug)]
pub enum LspError {
    #[error("Server not started: {0}")]
    ServerNotStarted(String),

    #[error("Server not initialized")]
    NotInitialized,

    #[error("IO error: {0}")]
    Io(String),

    #[error("JSON error: {0}")]
    Json(String),

    #[error("Protocol error: {0}")]
    Protocol(String),

    #[error("Request timeout")]
    Timeout,

    #[error("Server not found for language: {0}")]
    ServerNotFound(String),
}

impl RetryableError for LspError {
    fn is_retryable(&self) -> bool {
        matches!(self, LspError::Timeout)
    }

    fn retry_after_ms(&self) -> Option<u64> {
        match self {
            LspError::Timeout => Some(1000),
            _ => None,
        }
    }
}
