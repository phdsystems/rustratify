//! Error types for sprint management operations.

use thiserror::Error;

/// Error types that can occur during sprint management operations.
#[derive(Error, Debug)]
pub enum SprintError {
    /// Error occurred while parsing data
    #[error("Parse error: {0}")]
    ParseError(String),

    /// I/O error occurred
    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),

    /// Error occurred during synchronization
    #[error("Sync error: {0}")]
    SyncError(String),

    /// Validation error for invalid data
    #[error("Validation error: {0}")]
    ValidationError(String),
}

/// Result type alias for sprint operations.
pub type SprintResult<T> = Result<T, SprintError>;
