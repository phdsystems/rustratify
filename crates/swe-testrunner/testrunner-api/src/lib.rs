//! Test Runner API (Application Programming Interface)
//!
//! This crate defines the consumer-facing API for test execution and detection
//! following the SEA (Structured Extension Architecture) pattern.
//!
//! The API layer provides:
//! - Service traits: High-level interfaces for test execution and detection
//! - Re-exports from SPI: Makes common types accessible to API consumers

use async_trait::async_trait;
use rustratify::EventStream;
use std::path::Path;

// Re-export all SPI types for API consumers
pub use testrunner_spi::{
    DetectionResult, TestConfig, TestEvent, TestFile, TestOutput, TestResult, TestRunStatus,
    TestRunnerError, TestRunnerProvider,
};

/// Stream of test events produced during test execution (using rustratify::EventStream)
pub type TestEventStream = EventStream<TestEvent>;

/// Main consumer API for executing tests
///
/// This trait provides the L3 API layer for test execution, offering a high-level
/// interface for running tests and managing test runs through async streams.
#[async_trait]
pub trait TestExecutor: Send + Sync {
    /// Run tests and return a stream of events
    ///
    /// # Arguments
    /// * `project_path` - Path to the project root
    /// * `config` - Test configuration
    /// * `test_files` - Optional list of specific test files to run (None = run all)
    ///
    /// # Returns
    /// A tuple of (run_id, event_stream) where run_id uniquely identifies this test run
    async fn run(
        &self,
        project_path: &Path,
        config: TestConfig,
        test_files: Option<Vec<String>>,
    ) -> Result<(u32, TestEventStream), TestRunnerError>;

    /// Cancel a running test by run_id
    ///
    /// # Arguments
    /// * `run_id` - The unique identifier for the test run to cancel
    async fn cancel(&self, run_id: u32) -> Result<(), TestRunnerError>;

    /// Get status of a test run
    ///
    /// # Arguments
    /// * `run_id` - The unique identifier for the test run
    ///
    /// # Returns
    /// The current status of the test run, or None if the run_id is not found
    async fn status(&self, run_id: u32) -> Result<Option<TestRunStatus>, TestRunnerError>;
}

/// API for detecting test frameworks and discovering test files
///
/// This trait provides functionality to detect which test framework is configured
/// in a project and to discover test files.
#[async_trait]
pub trait TestDetector: Send + Sync {
    /// Detect which test framework is configured
    ///
    /// # Arguments
    /// * `project_path` - Path to the project root
    ///
    /// # Returns
    /// Detection result containing the identified framework and confidence level
    async fn detect(&self, project_path: &Path) -> Result<DetectionResult, TestRunnerError>;

    /// List all test files in the project
    ///
    /// # Arguments
    /// * `project_path` - Path to the project root
    ///
    /// # Returns
    /// A list of test files found in the project
    async fn list_tests(&self, project_path: &Path) -> Result<Vec<TestFile>, TestRunnerError>;
}
