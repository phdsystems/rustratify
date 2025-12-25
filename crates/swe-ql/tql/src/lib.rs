//! TQL - Testing Query Language
//!
//! SQL-like queries for test management and execution: tests, suites, coverage, and snapshots.
//!
//! # Example
//!
//! ```rust,ignore
//! use tql::{Tql, QueryEngine, MockTestingBackend};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let backend = MockTestingBackend::new();
//!     let tql = Tql::new(backend);
//!
//!     // Query tests
//!     let result = tql.execute("SELECT * FROM tests WHERE status = 'failed'").await?;
//!     println!("{:?}", result);
//!
//!     // Query coverage
//!     let result = tql.execute("SELECT * FROM coverage WHERE percentage < 80").await?;
//!     println!("{:?}", result);
//!
//!     // Run a test
//!     tql.execute("RUN TEST 'test-123'").await?;
//!
//!     // Update a snapshot
//!     tql.execute("UPDATE SNAPSHOT 'snap-456'").await?;
//!
//!     Ok(())
//! }
//! ```

mod backend;
mod rows;

pub use backend::*;
pub use rows::*;

use async_trait::async_trait;
use ql_api::{QlError, QueryEngine, QueryOptions, QueryResult, QueryStats, Result};
use ql_core::{Lexer, Parser, Statement};
use std::path::Path;

/// Helper to create a write result as QueryResult
#[allow(dead_code)]
fn write_result(message: String) -> QueryResult {
    QueryResult {
        columns: vec!["result".to_string()],
        rows: vec![vec![message]],
        stats: QueryStats::default(),
    }
}

/// TQL query engine for testing operations
pub struct Tql<B: TestingBackend> {
    backend: B,
}

impl<B: TestingBackend> Tql<B> {
    /// Create a new TQL instance with a custom backend
    pub fn new(backend: B) -> Self {
        Self { backend }
    }

    /// Get a reference to the backend
    pub fn backend(&self) -> &B {
        &self.backend
    }

    /// Parse a query string into an AST
    pub fn parse(&self, query: &str) -> Result<Statement> {
        let mut lexer = Lexer::new(query);
        let tokens = lexer.tokenize()?;
        let mut parser = Parser::new(tokens);
        parser.parse()
    }

    /// Execute a parsed statement
    async fn execute_statement(&self, stmt: Statement) -> Result<QueryResult> {
        use Statement::*;

        match stmt {
            Select(s) => self.execute_select(&s).await,
            // TODO: Add these operations when they are added to ql-core parser
            // RunTest(t) => {
            //     self.backend.run_test(&t.test_id).await?;
            //     Ok(write_result(format!("Running test '{}'", t.test_id)))
            // }
            // RunSuite(s) => {
            //     self.backend.run_suite(&s.suite_id).await?;
            //     Ok(write_result(format!("Running test suite '{}'", s.suite_id)))
            // }
            // SkipTest(t) => {
            //     self.backend.skip_test(&t.test_id).await?;
            //     Ok(write_result(format!("Skipped test '{}'", t.test_id)))
            // }
            // QuarantineTest(t) => {
            //     self.backend.quarantine_test(&t.test_id).await?;
            //     Ok(write_result(format!("Quarantined test '{}'", t.test_id)))
            // }
            // UpdateSnapshot(s) => {
            //     self.backend.update_snapshot(&s.snapshot_id).await?;
            //     Ok(write_result(format!("Updated snapshot '{}'", s.snapshot_id)))
            // }
            // Non-testing operations are not supported
            _ => Err(QlError::Other("Operation not supported by TQL".into())),
        }
    }

    async fn execute_select(&self, stmt: &ql_core::SelectStatement) -> Result<QueryResult> {
        let table = stmt.table.to_lowercase();

        let (columns, rows): (Vec<String>, Vec<Vec<String>>) = match table.as_str() {
            "tests" => {
                let data = self.backend.query_tests(None).await?;
                let cols = TestRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|t| {
                        vec![
                            t.id,
                            t.name,
                            t.suite,
                            t.status,
                            t.duration.to_string(),
                            t.file,
                            t.line.to_string(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "suites" => {
                let data = self.backend.query_suites(None).await?;
                let cols = SuiteRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|s| {
                        vec![
                            s.id,
                            s.name,
                            s.tests_count.to_string(),
                            s.passed.to_string(),
                            s.failed.to_string(),
                            s.skipped.to_string(),
                            s.duration.to_string(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "runs" => {
                let data = self.backend.query_runs(None).await?;
                let cols = RunRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|r| {
                        vec![
                            r.id,
                            r.suite_id,
                            r.status,
                            r.started_at,
                            r.duration.to_string(),
                            r.passed.to_string(),
                            r.failed.to_string(),
                            r.skipped.to_string(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "coverage" => {
                let data = self.backend.query_coverage(None).await?;
                let cols = CoverageRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|c| {
                        vec![
                            c.file,
                            c.lines_total.to_string(),
                            c.lines_covered.to_string(),
                            c.branches_total.to_string(),
                            c.branches_covered.to_string(),
                            c.percentage.to_string(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "flaky_tests" => {
                let data = self.backend.query_flaky_tests(None).await?;
                let cols = FlakyTestRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|f| {
                        vec![
                            f.id,
                            f.name,
                            f.suite,
                            f.failure_rate.to_string(),
                            f.last_failure,
                            f.occurrences.to_string(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "snapshots" => {
                let data = self.backend.query_snapshots(None).await?;
                let cols = SnapshotRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|s| {
                        vec![
                            s.id,
                            s.test_name,
                            s.path,
                            s.status,
                            s.updated_at,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            _ => return Err(QlError::UnknownTable(table)),
        };

        // Apply limit if specified
        let rows = if let Some(limit) = stmt.limit {
            rows.into_iter().take(limit).collect()
        } else {
            rows
        };

        Ok(QueryResult {
            columns,
            rows,
            stats: QueryStats::default(),
        })
    }
}

impl Tql<MockTestingBackend> {
    /// Create a new TQL instance with the mock backend for testing
    pub fn mock() -> Self {
        Self::new(MockTestingBackend::new())
    }
}

#[async_trait]
impl<B: TestingBackend> QueryEngine for Tql<B> {
    async fn execute(&self, query: &str) -> Result<QueryResult> {
        let stmt = self.parse(query)?;
        self.execute_statement(stmt).await
    }

    async fn execute_with_options(
        &self,
        query: &str,
        _options: QueryOptions,
    ) -> Result<QueryResult> {
        // TODO: Apply options (limit, offset, timeout)
        self.execute(query).await
    }

    fn validate(&self, query: &str) -> Result<()> {
        self.parse(query)?;
        Ok(())
    }

    fn path(&self) -> Option<&Path> {
        None // Testing is project-based, not path-based
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_tql() -> Tql<MockTestingBackend> {
        Tql::new(MockTestingBackend::new())
    }

    #[test]
    fn test_mock_constructor() {
        let tql = Tql::mock();
        assert!(tql.validate("SELECT * FROM tests").is_ok());
    }

    #[test]
    fn test_parse_select_tests() {
        let tql = create_tql();
        let result = tql.parse("SELECT * FROM tests");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_suites() {
        let tql = create_tql();
        let result = tql.parse("SELECT * FROM suites");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_coverage() {
        let tql = create_tql();
        let result = tql.parse("SELECT * FROM coverage");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_with_where() {
        let tql = create_tql();
        let result = tql.parse("SELECT * FROM tests WHERE status = 'failed'");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_with_limit() {
        let tql = create_tql();
        let result = tql.parse("SELECT * FROM tests LIMIT 10");
        assert!(result.is_ok());
    }

    // TODO: Uncomment these tests when testing operations are added to ql-core parser
    // #[test]
    // fn test_parse_run_test() {
    //     let tql = create_tql();
    //     let result = tql.parse("RUN TEST 'test-123'");
    //     assert!(result.is_ok());
    // }

    // #[test]
    // fn test_parse_run_suite() {
    //     let tql = create_tql();
    //     let result = tql.parse("RUN SUITE 'suite-456'");
    //     assert!(result.is_ok());
    // }

    // #[test]
    // fn test_parse_skip_test() {
    //     let tql = create_tql();
    //     let result = tql.parse("SKIP TEST 'test-789'");
    //     assert!(result.is_ok());
    // }

    // #[test]
    // fn test_parse_quarantine_test() {
    //     let tql = create_tql();
    //     let result = tql.parse("QUARANTINE TEST 'test-flaky'");
    //     assert!(result.is_ok());
    // }

    // #[test]
    // fn test_parse_update_snapshot() {
    //     let tql = create_tql();
    //     let result = tql.parse("UPDATE SNAPSHOT 'snap-123'");
    //     assert!(result.is_ok());
    // }

    #[tokio::test]
    async fn test_execute_select_tests() {
        let tql = create_tql();
        let result = tql.execute("SELECT * FROM tests").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 7);
        assert_eq!(result.rows.len(), 5);
    }

    #[tokio::test]
    async fn test_execute_select_suites() {
        let tql = create_tql();
        let result = tql.execute("SELECT * FROM suites").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 7);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_runs() {
        let tql = create_tql();
        let result = tql.execute("SELECT * FROM runs").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 8);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_coverage() {
        let tql = create_tql();
        let result = tql.execute("SELECT * FROM coverage").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 6);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_flaky_tests() {
        let tql = create_tql();
        let result = tql.execute("SELECT * FROM flaky_tests").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 6);
        assert_eq!(result.rows.len(), 2);
    }

    #[tokio::test]
    async fn test_execute_select_snapshots() {
        let tql = create_tql();
        let result = tql.execute("SELECT * FROM snapshots").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 5);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_select_with_limit() {
        let tql = create_tql();
        let result = tql.execute("SELECT * FROM tests LIMIT 2").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.rows.len(), 2);
    }

    #[tokio::test]
    async fn test_validate_query() {
        let tql = create_tql();
        assert!(tql.validate("SELECT * FROM tests").is_ok());
        assert!(tql.validate("SELECT * FROM coverage").is_ok());
        assert!(tql.validate("INVALID QUERY").is_err());
    }

    #[tokio::test]
    async fn test_unknown_table() {
        let tql = create_tql();
        let result = tql.execute("SELECT * FROM unknown_table").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_backend_run_test() {
        let backend = MockTestingBackend::new();
        let result = backend.run_test("test-123").await;
        assert!(result.is_ok());

        let result = backend.run_test("").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_backend_run_suite() {
        let backend = MockTestingBackend::new();
        let result = backend.run_suite("suite-123").await;
        assert!(result.is_ok());

        let result = backend.run_suite("").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_backend_skip_test() {
        let backend = MockTestingBackend::new();
        let result = backend.skip_test("test-123").await;
        assert!(result.is_ok());

        let result = backend.skip_test("").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_backend_quarantine_test() {
        let backend = MockTestingBackend::new();
        let result = backend.quarantine_test("test-flaky").await;
        assert!(result.is_ok());

        let result = backend.quarantine_test("").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_backend_update_snapshot() {
        let backend = MockTestingBackend::new();
        let result = backend.update_snapshot("snap-123").await;
        assert!(result.is_ok());

        let result = backend.update_snapshot("").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_data_variety() {
        let tql = create_tql();

        // Test tests have different statuses
        let result = tql.execute("SELECT * FROM tests").await.unwrap();
        let statuses: Vec<String> = result.rows.iter().map(|r| r[3].clone()).collect();
        assert!(statuses.contains(&"passed".to_string()));
        assert!(statuses.contains(&"failed".to_string()));
        assert!(statuses.contains(&"skipped".to_string()));

        // Test coverage has different percentages
        let result = tql.execute("SELECT * FROM coverage").await.unwrap();
        let percentages: Vec<f64> = result
            .rows
            .iter()
            .map(|r| r[5].parse::<f64>().unwrap_or(0.0))
            .collect();
        assert!(percentages.iter().any(|&p| p > 90.0));
        assert!(percentages.iter().any(|&p| p < 90.0));

        // Test runs have different statuses
        let result = tql.execute("SELECT * FROM runs").await.unwrap();
        let statuses: Vec<String> = result.rows.iter().map(|r| r[2].clone()).collect();
        assert!(statuses.contains(&"completed".to_string()));
        assert!(statuses.contains(&"running".to_string()));
    }
}
