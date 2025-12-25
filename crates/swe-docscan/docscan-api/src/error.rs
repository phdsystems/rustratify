//! API-level error types

use thiserror::Error;

/// Errors that can occur when using the documentation service
#[derive(Error, Debug)]
pub enum ServiceError {
    /// Project not found
    #[error("Project not found: {0}")]
    ProjectNotFound(String),

    /// Scan failed
    #[error("Scan failed: {0}")]
    ScanFailed(String),

    /// Service not initialized
    #[error("Service not initialized")]
    NotInitialized,
}

/// Result type for service operations
pub type ServiceResult<T> = Result<T, ServiceError>;
