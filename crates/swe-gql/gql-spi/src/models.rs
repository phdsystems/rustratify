//! Git data types and query result models
//!
//! This module contains all shared model types used across GQL layers,
//! following the SEA pattern where SPI defines core types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::time::Duration;

// ========================================
// Git Data Types
// ========================================

/// Commit information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommitRow {
    pub id: String,
    pub short_id: String,
    pub message: String,
    pub author: String,
    pub author_email: String,
    pub date: DateTime<Utc>,
    pub committer: String,
    pub committer_email: String,
    pub committer_date: DateTime<Utc>,
    pub parents: Vec<String>,
}

/// Branch information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BranchRow {
    pub name: String,
    pub remote: Option<String>,
    pub tracking: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub is_head: bool,
    pub commit: String,
}

/// Tag information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TagRow {
    pub name: String,
    pub commit: String,
    pub message: Option<String>,
    pub tagger: Option<String>,
    pub tagger_email: Option<String>,
    pub date: Option<DateTime<Utc>>,
    pub is_annotated: bool,
}

/// Diff file information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiffRow {
    pub file: String,
    pub old_file: Option<String>,
    pub status: DiffStatus,
    pub additions: usize,
    pub deletions: usize,
    pub hunks: Vec<DiffHunk>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DiffStatus {
    Added,
    Modified,
    Deleted,
    Renamed,
    Copied,
    TypeChanged,
    Untracked,
    Ignored,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiffHunk {
    pub old_start: u32,
    pub old_lines: u32,
    pub new_start: u32,
    pub new_lines: u32,
    pub header: String,
    pub lines: Vec<DiffLine>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiffLine {
    pub origin: DiffLineOrigin,
    pub content: String,
    pub old_lineno: Option<u32>,
    pub new_lineno: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DiffLineOrigin {
    Context,
    Addition,
    Deletion,
    Header,
    Binary,
}

/// Blame line information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlameRow {
    pub line: usize,
    pub content: String,
    pub commit: String,
    pub short_commit: String,
    pub author: String,
    pub author_email: String,
    pub date: DateTime<Utc>,
    pub original_line: usize,
    pub original_file: Option<String>,
}

/// File status information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatusRow {
    pub file: String,
    pub status: FileStatus,
    pub staged: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FileStatus {
    New,
    Modified,
    Deleted,
    Renamed,
    Copied,
    Untracked,
    Ignored,
    Conflicted,
}

/// Remote information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemoteRow {
    pub name: String,
    pub url: String,
    pub push_url: Option<String>,
}

/// Stash entry information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StashRow {
    pub index: usize,
    pub message: String,
    pub branch: Option<String>,
    pub commit: String,
    pub date: DateTime<Utc>,
}

/// File tree entry
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileRow {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    pub size: Option<u64>,
    pub mode: u32,
}

/// Generic row type for dynamic results
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Row {
    Commit(CommitRow),
    Branch(BranchRow),
    Tag(TagRow),
    Diff(DiffRow),
    Blame(BlameRow),
    Status(StatusRow),
    Remote(RemoteRow),
    Stash(StashRow),
    File(FileRow),
}

impl Row {
    pub fn as_commit(&self) -> Option<&CommitRow> {
        match self {
            Row::Commit(r) => Some(r),
            _ => None,
        }
    }

    pub fn as_branch(&self) -> Option<&BranchRow> {
        match self {
            Row::Branch(r) => Some(r),
            _ => None,
        }
    }

    pub fn as_tag(&self) -> Option<&TagRow> {
        match self {
            Row::Tag(r) => Some(r),
            _ => None,
        }
    }
}

// ========================================
// Query Result Types
// ========================================

/// Result of a GQL query execution
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueryResult {
    /// Rows returned by the query
    pub rows: Vec<Row>,
    /// Total number of matching rows (may exceed rows.len() if limited)
    pub total_count: usize,
    /// Whether results were truncated due to LIMIT
    pub truncated: bool,
    /// Columns returned
    pub columns: Vec<String>,
    /// Execution statistics
    pub stats: QueryStats,
}

impl QueryResult {
    /// Create an empty result
    pub fn empty() -> Self {
        Self {
            rows: vec![],
            total_count: 0,
            truncated: false,
            columns: vec![],
            stats: QueryStats::default(),
        }
    }

    /// Create a result with rows
    pub fn with_rows(rows: Vec<Row>, columns: Vec<String>) -> Self {
        let count = rows.len();
        Self {
            rows,
            total_count: count,
            truncated: false,
            columns,
            stats: QueryStats::default(),
        }
    }

    /// Check if result is empty
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Get number of rows
    pub fn len(&self) -> usize {
        self.rows.len()
    }
}

/// Query execution statistics
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct QueryStats {
    /// Time taken to parse the query
    pub parse_time_ms: u64,
    /// Time taken to optimize the query
    pub optimize_time_ms: u64,
    /// Time taken to execute the query
    pub execute_time_ms: u64,
    /// Total time
    pub total_time_ms: u64,
    /// Number of git objects scanned
    pub objects_scanned: usize,
    /// Whether query was served from cache
    pub cache_hit: bool,
}

impl QueryStats {
    /// Create stats from durations
    pub fn from_durations(parse: Duration, optimize: Duration, execute: Duration) -> Self {
        let parse_ms = parse.as_millis() as u64;
        let optimize_ms = optimize.as_millis() as u64;
        let execute_ms = execute.as_millis() as u64;
        Self {
            parse_time_ms: parse_ms,
            optimize_time_ms: optimize_ms,
            execute_time_ms: execute_ms,
            total_time_ms: parse_ms + optimize_ms + execute_ms,
            objects_scanned: 0,
            cache_hit: false,
        }
    }
}

/// Execution plan for EXPLAIN queries
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExecutionPlan {
    /// Plan steps
    pub steps: Vec<PlanStep>,
    /// Estimated cost
    pub estimated_cost: f64,
    /// Estimated rows
    pub estimated_rows: usize,
}

impl ExecutionPlan {
    pub fn new() -> Self {
        Self {
            steps: vec![],
            estimated_cost: 0.0,
            estimated_rows: 0,
        }
    }

    pub fn add_step(&mut self, step: PlanStep) {
        self.estimated_cost += step.cost;
        self.steps.push(step);
    }
}

impl Default for ExecutionPlan {
    fn default() -> Self {
        Self::new()
    }
}

/// A step in the execution plan
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanStep {
    /// Step type
    pub operation: String,
    /// Description
    pub description: String,
    /// Estimated cost (lower is better)
    pub cost: f64,
    /// Estimated output rows
    pub rows: usize,
    /// Child steps
    pub children: Vec<PlanStep>,
}

impl PlanStep {
    pub fn new(operation: impl Into<String>, description: impl Into<String>, cost: f64) -> Self {
        Self {
            operation: operation.into(),
            description: description.into(),
            cost,
            rows: 0,
            children: vec![],
        }
    }

    pub fn with_rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }

    pub fn with_child(mut self, child: PlanStep) -> Self {
        self.children.push(child);
        self
    }
}

/// Write operation result
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WriteResult {
    /// Number of rows affected
    pub rows_affected: usize,
    /// Generated ID (for INSERT)
    pub generated_id: Option<String>,
    /// Status message
    pub message: String,
}

impl WriteResult {
    pub fn success(rows_affected: usize, message: impl Into<String>) -> Self {
        Self {
            rows_affected,
            generated_id: None,
            message: message.into(),
        }
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.generated_id = Some(id.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_commit_row() {
        let commit = CommitRow {
            id: "abc123".to_string(),
            short_id: "abc123".to_string(),
            message: "Initial commit".to_string(),
            author: "elvis".to_string(),
            author_email: "elvis@example.com".to_string(),
            date: Utc::now(),
            committer: "elvis".to_string(),
            committer_email: "elvis@example.com".to_string(),
            committer_date: Utc::now(),
            parents: vec![],
        };
        assert_eq!(commit.author, "elvis");
    }

    #[test]
    fn test_row_as_commit() {
        let commit = CommitRow {
            id: "abc123".to_string(),
            short_id: "abc123".to_string(),
            message: "test".to_string(),
            author: "test".to_string(),
            author_email: "test@test.com".to_string(),
            date: Utc::now(),
            committer: "test".to_string(),
            committer_email: "test@test.com".to_string(),
            committer_date: Utc::now(),
            parents: vec![],
        };
        let row = Row::Commit(commit);
        assert!(row.as_commit().is_some());
        assert!(row.as_branch().is_none());
    }

    #[test]
    fn test_query_result_empty() {
        let result = QueryResult::empty();
        assert!(result.is_empty());
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_execution_plan() {
        let mut plan = ExecutionPlan::new();
        plan.add_step(PlanStep::new("Scan", "Scan commits table", 10.0));
        plan.add_step(PlanStep::new("Filter", "Apply WHERE clause", 5.0));
        assert_eq!(plan.steps.len(), 2);
        assert_eq!(plan.estimated_cost, 15.0);
    }

    #[test]
    fn test_write_result() {
        let result = WriteResult::success(1, "Commit created")
            .with_id("abc123");
        assert_eq!(result.rows_affected, 1);
        assert_eq!(result.generated_id, Some("abc123".to_string()));
    }
}
