//! Testing Backend trait definition

use async_trait::async_trait;
use ql_api::Result;
use serde::{Deserialize, Serialize};

/// Filters for test queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestFilters {
    pub suite: Option<String>,
    pub status: Option<String>,
    pub name_pattern: Option<String>,
}

/// Filters for suite queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuiteFilters {
    pub name_pattern: Option<String>,
}

/// Filters for run queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunFilters {
    pub suite_id: Option<String>,
    pub status: Option<String>,
}

/// Filters for coverage queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverageFilters {
    pub file_pattern: Option<String>,
    pub min_coverage: Option<f64>,
}

/// Filters for flaky test queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlakyTestFilters {
    pub min_failure_rate: Option<f64>,
    pub suite: Option<String>,
}

/// Filters for snapshot queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotFilters {
    pub test_name: Option<String>,
    pub status: Option<String>,
}

/// Test data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestData {
    pub id: String,
    pub name: String,
    pub suite: String,
    pub status: String,
    pub duration: f64,
    pub file: String,
    pub line: u32,
}

/// Suite data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuiteData {
    pub id: String,
    pub name: String,
    pub tests_count: u32,
    pub passed: u32,
    pub failed: u32,
    pub skipped: u32,
    pub duration: f64,
}

/// Run data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunData {
    pub id: String,
    pub suite_id: String,
    pub status: String,
    pub started_at: String,
    pub duration: f64,
    pub passed: u32,
    pub failed: u32,
    pub skipped: u32,
}

/// Coverage data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverageData {
    pub file: String,
    pub lines_total: u32,
    pub lines_covered: u32,
    pub branches_total: u32,
    pub branches_covered: u32,
    pub percentage: f64,
}

/// Flaky test data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlakyTestData {
    pub id: String,
    pub name: String,
    pub suite: String,
    pub failure_rate: f64,
    pub last_failure: String,
    pub occurrences: u32,
}

/// Snapshot data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotData {
    pub id: String,
    pub test_name: String,
    pub path: String,
    pub status: String,
    pub updated_at: String,
}

/// Trait for testing backends (Jest, pytest, JUnit, etc.)
#[async_trait]
pub trait TestingBackend: Send + Sync {
    /// Query tests with filters
    async fn query_tests(&self, filters: Option<&TestFilters>) -> Result<Vec<TestData>>;

    /// Query test suites with filters
    async fn query_suites(&self, filters: Option<&SuiteFilters>) -> Result<Vec<SuiteData>>;

    /// Query test runs with filters
    async fn query_runs(&self, filters: Option<&RunFilters>) -> Result<Vec<RunData>>;

    /// Query code coverage with filters
    async fn query_coverage(&self, filters: Option<&CoverageFilters>) -> Result<Vec<CoverageData>>;

    /// Query flaky tests with filters
    async fn query_flaky_tests(&self, filters: Option<&FlakyTestFilters>) -> Result<Vec<FlakyTestData>>;

    /// Query snapshots with filters
    async fn query_snapshots(&self, filters: Option<&SnapshotFilters>) -> Result<Vec<SnapshotData>>;

    /// Run a specific test
    async fn run_test(&self, test_id: &str) -> Result<()>;

    /// Run a test suite
    async fn run_suite(&self, suite_id: &str) -> Result<()>;

    /// Skip a test
    async fn skip_test(&self, test_id: &str) -> Result<()>;

    /// Quarantine a flaky test
    async fn quarantine_test(&self, test_id: &str) -> Result<()>;

    /// Update a snapshot
    async fn update_snapshot(&self, snapshot_id: &str) -> Result<()>;
}

/// Mock implementation of TestingBackend for testing and development
#[derive(Debug, Clone)]
pub struct MockTestingBackend;

impl MockTestingBackend {
    /// Create a new mock backend
    pub fn new() -> Self {
        Self
    }
}

impl Default for MockTestingBackend {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl TestingBackend for MockTestingBackend {
    async fn query_tests(&self, _filters: Option<&TestFilters>) -> Result<Vec<TestData>> {
        Ok(vec![
            TestData {
                id: "test-1".to_string(),
                name: "should_authenticate_user".to_string(),
                suite: "auth".to_string(),
                status: "passed".to_string(),
                duration: 0.125,
                file: "tests/auth.rs".to_string(),
                line: 42,
            },
            TestData {
                id: "test-2".to_string(),
                name: "should_validate_token".to_string(),
                suite: "auth".to_string(),
                status: "passed".to_string(),
                duration: 0.089,
                file: "tests/auth.rs".to_string(),
                line: 78,
            },
            TestData {
                id: "test-3".to_string(),
                name: "should_handle_invalid_credentials".to_string(),
                suite: "auth".to_string(),
                status: "failed".to_string(),
                duration: 0.156,
                file: "tests/auth.rs".to_string(),
                line: 102,
            },
            TestData {
                id: "test-4".to_string(),
                name: "should_process_payment".to_string(),
                suite: "payments".to_string(),
                status: "passed".to_string(),
                duration: 0.234,
                file: "tests/payments.rs".to_string(),
                line: 25,
            },
            TestData {
                id: "test-5".to_string(),
                name: "should_render_component".to_string(),
                suite: "ui".to_string(),
                status: "skipped".to_string(),
                duration: 0.0,
                file: "tests/ui.test.tsx".to_string(),
                line: 15,
            },
        ])
    }

    async fn query_suites(&self, _filters: Option<&SuiteFilters>) -> Result<Vec<SuiteData>> {
        Ok(vec![
            SuiteData {
                id: "suite-1".to_string(),
                name: "auth".to_string(),
                tests_count: 12,
                passed: 10,
                failed: 2,
                skipped: 0,
                duration: 1.245,
            },
            SuiteData {
                id: "suite-2".to_string(),
                name: "payments".to_string(),
                tests_count: 8,
                passed: 8,
                failed: 0,
                skipped: 0,
                duration: 2.134,
            },
            SuiteData {
                id: "suite-3".to_string(),
                name: "ui".to_string(),
                tests_count: 25,
                passed: 22,
                failed: 0,
                skipped: 3,
                duration: 5.678,
            },
        ])
    }

    async fn query_runs(&self, _filters: Option<&RunFilters>) -> Result<Vec<RunData>> {
        Ok(vec![
            RunData {
                id: "run-1".to_string(),
                suite_id: "suite-1".to_string(),
                status: "completed".to_string(),
                started_at: "2025-12-24T10:00:00Z".to_string(),
                duration: 1.245,
                passed: 10,
                failed: 2,
                skipped: 0,
            },
            RunData {
                id: "run-2".to_string(),
                suite_id: "suite-2".to_string(),
                status: "completed".to_string(),
                started_at: "2025-12-24T10:01:30Z".to_string(),
                duration: 2.134,
                passed: 8,
                failed: 0,
                skipped: 0,
            },
            RunData {
                id: "run-3".to_string(),
                suite_id: "suite-3".to_string(),
                status: "running".to_string(),
                started_at: "2025-12-24T10:03:00Z".to_string(),
                duration: 3.456,
                passed: 18,
                failed: 0,
                skipped: 2,
            },
        ])
    }

    async fn query_coverage(&self, _filters: Option<&CoverageFilters>) -> Result<Vec<CoverageData>> {
        Ok(vec![
            CoverageData {
                file: "src/auth.rs".to_string(),
                lines_total: 150,
                lines_covered: 142,
                branches_total: 45,
                branches_covered: 40,
                percentage: 94.67,
            },
            CoverageData {
                file: "src/payments.rs".to_string(),
                lines_total: 200,
                lines_covered: 188,
                branches_total: 60,
                branches_covered: 57,
                percentage: 94.00,
            },
            CoverageData {
                file: "src/ui/components.tsx".to_string(),
                lines_total: 300,
                lines_covered: 255,
                branches_total: 80,
                branches_covered: 65,
                percentage: 85.00,
            },
        ])
    }

    async fn query_flaky_tests(&self, _filters: Option<&FlakyTestFilters>) -> Result<Vec<FlakyTestData>> {
        Ok(vec![
            FlakyTestData {
                id: "test-6".to_string(),
                name: "should_handle_race_condition".to_string(),
                suite: "integration".to_string(),
                failure_rate: 0.15,
                last_failure: "2025-12-24T09:30:00Z".to_string(),
                occurrences: 12,
            },
            FlakyTestData {
                id: "test-7".to_string(),
                name: "should_timeout_gracefully".to_string(),
                suite: "network".to_string(),
                failure_rate: 0.08,
                last_failure: "2025-12-23T14:20:00Z".to_string(),
                occurrences: 5,
            },
        ])
    }

    async fn query_snapshots(&self, _filters: Option<&SnapshotFilters>) -> Result<Vec<SnapshotData>> {
        Ok(vec![
            SnapshotData {
                id: "snap-1".to_string(),
                test_name: "should_render_button".to_string(),
                path: "__snapshots__/button.snap".to_string(),
                status: "passed".to_string(),
                updated_at: "2025-12-20T10:00:00Z".to_string(),
            },
            SnapshotData {
                id: "snap-2".to_string(),
                test_name: "should_render_modal".to_string(),
                path: "__snapshots__/modal.snap".to_string(),
                status: "outdated".to_string(),
                updated_at: "2025-12-15T14:30:00Z".to_string(),
            },
            SnapshotData {
                id: "snap-3".to_string(),
                test_name: "should_render_table".to_string(),
                path: "__snapshots__/table.snap".to_string(),
                status: "passed".to_string(),
                updated_at: "2025-12-22T16:45:00Z".to_string(),
            },
        ])
    }

    async fn run_test(&self, test_id: &str) -> Result<()> {
        if test_id.is_empty() {
            return Err(ql_api::QlError::Other("Test ID cannot be empty".into()));
        }
        Ok(())
    }

    async fn run_suite(&self, suite_id: &str) -> Result<()> {
        if suite_id.is_empty() {
            return Err(ql_api::QlError::Other("Suite ID cannot be empty".into()));
        }
        Ok(())
    }

    async fn skip_test(&self, test_id: &str) -> Result<()> {
        if test_id.is_empty() {
            return Err(ql_api::QlError::Other("Test ID cannot be empty".into()));
        }
        Ok(())
    }

    async fn quarantine_test(&self, test_id: &str) -> Result<()> {
        if test_id.is_empty() {
            return Err(ql_api::QlError::Other("Test ID cannot be empty".into()));
        }
        Ok(())
    }

    async fn update_snapshot(&self, snapshot_id: &str) -> Result<()> {
        if snapshot_id.is_empty() {
            return Err(ql_api::QlError::Other("Snapshot ID cannot be empty".into()));
        }
        Ok(())
    }
}
