//! Consumer-facing error types for terminal operations

use terminal_spi::{EnvironmentError, SessionId};
use thiserror::Error;

/// Main error type for terminal operations (consumer-facing)
#[derive(Debug, Error)]
pub enum TerminalError {
    /// Session not found
    #[error("session not found: {0}")]
    SessionNotFound(SessionId),

    /// Shell binary not found
    #[error("shell not found: {0}")]
    ShellNotFound(String),

    /// Failed to create session
    #[error("failed to create session: {0}")]
    SessionCreation(String),

    /// Environment-specific error (wraps provider errors)
    #[error("environment error: {0}")]
    Environment(#[from] EnvironmentError),

    /// I/O error
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Session is closed
    #[error("session is closed: {0}")]
    SessionClosed(SessionId),

    /// Configuration error
    #[error("configuration error: {0}")]
    Config(String),

    /// Lock acquisition failed
    #[error("failed to acquire lock: {0}")]
    Lock(String),
}

/// Result type alias for terminal operations
pub type TerminalResult<T> = Result<T, TerminalError>;
