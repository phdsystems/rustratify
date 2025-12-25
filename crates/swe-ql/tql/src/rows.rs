//! Row types for TQL query results

use serde::{Deserialize, Serialize};

/// Test row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestRow {
    pub id: String,
    pub name: String,
    pub suite: String,
    pub status: String,
    pub duration: f64,
    pub file: String,
    pub line: u32,
}

impl TestRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "name", "suite", "status", "duration", "file", "line"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "suite" => Some(self.suite.clone()),
            "status" => Some(self.status.clone()),
            "duration" => Some(self.duration.to_string()),
            "file" => Some(self.file.clone()),
            "line" => Some(self.line.to_string()),
            _ => None,
        }
    }
}

/// Suite row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuiteRow {
    pub id: String,
    pub name: String,
    pub tests_count: u32,
    pub passed: u32,
    pub failed: u32,
    pub skipped: u32,
    pub duration: f64,
}

impl SuiteRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "name", "tests_count", "passed", "failed", "skipped", "duration"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "tests_count" => Some(self.tests_count.to_string()),
            "passed" => Some(self.passed.to_string()),
            "failed" => Some(self.failed.to_string()),
            "skipped" => Some(self.skipped.to_string()),
            "duration" => Some(self.duration.to_string()),
            _ => None,
        }
    }
}

/// Run row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunRow {
    pub id: String,
    pub suite_id: String,
    pub status: String,
    pub started_at: String,
    pub duration: f64,
    pub passed: u32,
    pub failed: u32,
    pub skipped: u32,
}

impl RunRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "suite_id", "status", "started_at", "duration", "passed", "failed", "skipped"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "suite_id" => Some(self.suite_id.clone()),
            "status" => Some(self.status.clone()),
            "started_at" => Some(self.started_at.clone()),
            "duration" => Some(self.duration.to_string()),
            "passed" => Some(self.passed.to_string()),
            "failed" => Some(self.failed.to_string()),
            "skipped" => Some(self.skipped.to_string()),
            _ => None,
        }
    }
}

/// Coverage row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverageRow {
    pub file: String,
    pub lines_total: u32,
    pub lines_covered: u32,
    pub branches_total: u32,
    pub branches_covered: u32,
    pub percentage: f64,
}

impl CoverageRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["file", "lines_total", "lines_covered", "branches_total", "branches_covered", "percentage"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "file" => Some(self.file.clone()),
            "lines_total" => Some(self.lines_total.to_string()),
            "lines_covered" => Some(self.lines_covered.to_string()),
            "branches_total" => Some(self.branches_total.to_string()),
            "branches_covered" => Some(self.branches_covered.to_string()),
            "percentage" => Some(self.percentage.to_string()),
            _ => None,
        }
    }
}

/// Flaky test row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlakyTestRow {
    pub id: String,
    pub name: String,
    pub suite: String,
    pub failure_rate: f64,
    pub last_failure: String,
    pub occurrences: u32,
}

impl FlakyTestRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "name", "suite", "failure_rate", "last_failure", "occurrences"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "suite" => Some(self.suite.clone()),
            "failure_rate" => Some(self.failure_rate.to_string()),
            "last_failure" => Some(self.last_failure.clone()),
            "occurrences" => Some(self.occurrences.to_string()),
            _ => None,
        }
    }
}

/// Snapshot row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotRow {
    pub id: String,
    pub test_name: String,
    pub path: String,
    pub status: String,
    pub updated_at: String,
}

impl SnapshotRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "test_name", "path", "status", "updated_at"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "test_name" => Some(self.test_name.clone()),
            "path" => Some(self.path.clone()),
            "status" => Some(self.status.clone()),
            "updated_at" => Some(self.updated_at.clone()),
            _ => None,
        }
    }
}

/// Generic row enum for query results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TqlRow {
    Test(TestRow),
    Suite(SuiteRow),
    Run(RunRow),
    Coverage(CoverageRow),
    FlakyTest(FlakyTestRow),
    Snapshot(SnapshotRow),
}

impl TqlRow {
    pub fn get(&self, column: &str) -> Option<String> {
        match self {
            TqlRow::Test(r) => r.get(column),
            TqlRow::Suite(r) => r.get(column),
            TqlRow::Run(r) => r.get(column),
            TqlRow::Coverage(r) => r.get(column),
            TqlRow::FlakyTest(r) => r.get(column),
            TqlRow::Snapshot(r) => r.get(column),
        }
    }
}
