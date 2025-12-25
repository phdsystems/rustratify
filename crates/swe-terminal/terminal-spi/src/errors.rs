//! Provider-level error types for terminal operations

use thiserror::Error;

/// Environment-specific errors created by providers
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
