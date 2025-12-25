//! Error types for documentation scanner
//!
//! This module defines error types used at the SPI (provider) layer.

use thiserror::Error;

/// Errors that can occur during documentation scanning
#[derive(Error, Debug)]
pub enum ScanError {
    /// Project path does not exist
    #[error("Project path does not exist: {0}")]
    ProjectNotFound(String),

    /// Failed to read file
    #[error("Failed to read file: {path} - {reason}")]
    FileReadError { path: String, reason: String },

    /// Failed to walk directory
    #[error("Failed to walk directory: {path} - {reason}")]
    DirectoryWalkError { path: String, reason: String },

    /// Invalid configuration
    #[error("Invalid configuration: {0}")]
    ConfigError(String),

    /// IO error
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

/// Result type for scanner operations
pub type ScanResult<T> = Result<T, ScanError>;
