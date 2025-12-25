use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Configuration for test execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestConfig {
    pub reporter: Option<String>,
    pub workers: Option<usize>,
    pub headed: Option<bool>,
    pub browser: Option<String>,
    pub timeout: Option<u64>,
    pub retries: Option<u32>,
    pub grep: Option<String>,
    pub project: Option<String>,
    pub update_snapshots: Option<bool>,
    pub ui: Option<bool>,
    pub debug: Option<bool>,
}

/// Output from a test process (stdout/stderr)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestOutput {
    pub run_id: String,
    pub line: String,
    pub stream: String,
    pub timestamp: u64,
}

/// Result of a single test
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestResult {
    pub run_id: String,
    pub spec_file: String,
    pub test_name: String,
    pub status: String,
    pub duration_ms: u64,
    pub error: Option<String>,
    pub screenshots: Vec<String>,
    pub videos: Vec<String>,
}

/// Status of a test run
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestRunStatus {
    pub run_id: String,
    pub status: String,
    pub total_tests: u32,
    pub passed: u32,
    pub failed: u32,
    pub skipped: u32,
    pub duration_ms: u64,
}

/// Result of test framework detection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectionResult {
    pub detected: bool,
    pub config_path: Option<String>,
    pub package_json_has_dep: bool,
    pub version: Option<String>,
}

/// Represents a test file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestFile {
    pub path: String,
    pub name: String,
}

/// Events emitted during test execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TestEvent {
    Output(TestOutput),
    Progress(TestRunStatus),
    Complete(TestRunStatus),
}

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
