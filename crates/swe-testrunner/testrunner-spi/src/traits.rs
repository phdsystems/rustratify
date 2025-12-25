//! Provider traits for test runner SPI
//!
//! This module contains the provider traits that define the contract
//! for test framework implementations following the SEA pattern.

use async_trait::async_trait;
use rustratify::Provider;
use std::path::Path;

use crate::errors::TestRunnerError;
use crate::models::{DetectionResult, TestFile};

/// Test runner provider trait
///
/// Extends rustratify::Provider with test-runner specific async methods.
/// Implementations provide language/framework-specific test execution capabilities.
#[async_trait]
pub trait TestRunnerProvider: Provider {
    /// Detect if this provider is configured in the project
    async fn detect(&self, project_path: &Path) -> Result<DetectionResult, TestRunnerError>;

    /// List test files in the project
    async fn list_tests(&self, project_path: &Path) -> Result<Vec<TestFile>, TestRunnerError>;
}

/// Test process trait for managing running tests
#[async_trait]
pub trait TestProcess: Send + Sync {
    /// Get the run ID
    fn run_id(&self) -> u32;

    /// Cancel the running test
    async fn cancel(&self) -> Result<(), TestRunnerError>;

    /// Check if still running
    fn is_running(&self) -> bool;
}
