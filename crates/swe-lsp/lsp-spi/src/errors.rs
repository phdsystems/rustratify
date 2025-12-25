//! Error types for LSP

use rustboot_error::impl_retryable_error;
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

impl_retryable_error! {
    for LspError =>
    is_retryable: LspError::Timeout,
    retry_after: {
        LspError::Timeout => Some(1000),
    }
}
