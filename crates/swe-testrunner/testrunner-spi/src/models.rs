//! Shared model types for test runner SPI
//!
//! This module contains all the data structures used across the test runner
//! following the SEA pattern. These types are shared between SPI and API layers.

use serde::{Deserialize, Serialize};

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

/// Events emitted during test execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TestEvent {
    Output(TestOutput),
    Progress(TestRunStatus),
    Complete(TestRunStatus),
}
