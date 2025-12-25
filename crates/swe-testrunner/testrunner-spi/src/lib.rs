use async_trait::async_trait;
use rustratify::Provider;
use std::path::Path;

// Re-export common types
pub use testrunner_common::*;

// Re-export rustratify Provider for convenience
pub use rustratify::Provider as RustratifyProvider;

/// Result of provider detection
#[derive(Debug, Clone)]
pub struct DetectionResult {
    /// Whether the provider is configured
    pub is_configured: bool,
    /// Optional configuration path found
    pub config_path: Option<std::path::PathBuf>,
    /// Provider version if detected
    pub version: Option<String>,
}

/// Represents a test file
#[derive(Debug, Clone)]
pub struct TestFile {
    /// Absolute path to the test file
    pub path: std::path::PathBuf,
    /// Relative path from project root
    pub relative_path: std::path::PathBuf,
    /// Test framework (e.g., "playwright", "cypress")
    pub framework: String,
}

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
