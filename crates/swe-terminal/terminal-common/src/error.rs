//! Error types for terminal operations

use crate::SessionId;
use thiserror::Error;

/// Main error type for terminal operations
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

    /// Environment-specific error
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

/// Environment-specific errors
#[derive(Debug, Error)]
pub enum EnvironmentError {
    /// PTY-specific error
    #[error("PTY error: {0}")]
    Pty(String),

    /// SSH-specific error
    #[error("SSH error: {0}")]
    Ssh(String),

    /// Container-specific error
    #[error("container error: {0}")]
    Container(String),

    /// Pipe-specific error
    #[error("pipe error: {0}")]
    Pipe(String),

    /// Environment not supported
    #[error("environment not supported: {0}")]
    NotSupported(String),

    /// Connection failed
    #[error("connection failed: {0}")]
    Connection(String),

    /// Authentication failed
    #[error("authentication failed: {0}")]
    Authentication(String),
}

/// Result type alias for terminal operations
pub type TerminalResult<T> = Result<T, TerminalError>;
