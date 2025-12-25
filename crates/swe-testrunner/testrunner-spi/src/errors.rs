//! Error types for test runner SPI
//!
//! This module contains all error types used across the test runner
//! following the SEA pattern.

use thiserror::Error;

/// Errors that can occur during test running
#[derive(Error, Debug)]
pub enum TestRunnerError {
    #[error("Test framework not detected in project")]
    NotDetected,

    #[error("Failed to spawn test process: {0}")]
    ProcessSpawnFailed(String),

    #[error("Test process was killed")]
    ProcessKilled,

    #[error("Invalid test configuration: {0}")]
    InvalidConfig(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
