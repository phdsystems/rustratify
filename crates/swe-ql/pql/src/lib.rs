//! PQL - Projects Query Language
//!
//! SQL-like queries for project management systems including issues, epics, sprints, and more.
//!
//! # Example
//!
//! ```rust,ignore
//! use pql::{Pql, QueryEngine, MockProjectsBackend};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let backend = MockProjectsBackend::new();
//!     let pql = Pql::new(backend);
//!
//!     // Query issues
//!     let result = pql.execute("SELECT * FROM issues WHERE status = 'Open'").await?;
//!     println!("{:?}", result);
//!
//!     // Create an issue
//!     pql.execute("CREATE ISSUE 'Fix login bug' DESCRIPTION 'Users cannot log in'").await?;
//!
//!     // Query sprints
//!     let result = pql.execute("SELECT * FROM sprints WHERE status = 'Active'").await?;
//!     println!("{:?}", result);
//!
//!     Ok(())
//! }
//! ```

mod backend;
mod rows;

pub use backend::{ProjectsBackend, MockProjectsBackend};
pub use rows::*;

use async_trait::async_trait;
use ql_api::{QlError, QueryEngine, QueryOptions, QueryResult, QueryStats, Result};
use ql_core::{Lexer, Parser, Statement};
use std::path::Path;

/// Helper to create a write result as QueryResult
fn write_result(message: String) -> QueryResult {
    QueryResult {
        columns: vec!["result".to_string()],
        rows: vec![vec![message]],
        stats: QueryStats::default(),
    }
}

/// PQL query engine for project management operations
pub struct Pql<B: ProjectsBackend> {
    backend: B,
}

impl<B: ProjectsBackend> Pql<B> {
    /// Create a new PQL instance with a custom backend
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

            // Projects write operations
            CreateIssue(s) => {
                // Note: s.project field is ignored for now in PQL backend
                let result = self
                    .backend
                    .create_issue(&s.title, s.description.as_deref())
                    .await?;
                Ok(write_result(result))
            }

            AssignIssue(s) => {
                self.backend.assign_issue(&s.issue_id, &s.assignee).await?;
                Ok(write_result(format!(
                    "Assigned issue {} to {}",
                    s.issue_id, s.assignee
                )))
            }

            TransitionIssue(s) => {
                self.backend
                    .transition_issue(&s.issue_id, &s.status)
                    .await?;
                Ok(write_result(format!(
                    "Transitioned issue {} to {}",
                    s.issue_id, s.status
                )))
            }

            CloseIssue(s) => {
                self.backend.close_issue(&s.issue_id).await?;
                Ok(write_result(format!("Closed issue {}", s.issue_id)))
            }

            AddComment(s) => {
                let result = self
                    .backend
                    .add_comment(&s.issue_id, &s.comment)
                    .await?;
                Ok(write_result(result))
            }

            // Other operations not supported by PQL
            _ => Err(QlError::Other("Operation not supported by PQL".into())),
        }
    }

    async fn execute_select(&self, stmt: &ql_core::SelectStatement) -> Result<QueryResult> {
        let table = stmt.table.to_lowercase();

        let (columns, rows): (Vec<String>, Vec<Vec<String>>) = match table.as_str() {
            "issues" => {
                let data = self.backend.query_issues().await?;
                let cols = IssueRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|i| {
                        vec![
                            i.id,
                            i.title,
                            i.status,
                            i.priority,
                            i.assignee,
                            i.reporter,
                            i.created_at,
                            i.updated_at,
                            i.labels,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "epics" => {
                let data = self.backend.query_epics().await?;
                let cols = EpicRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|e| {
                        vec![
                            e.id,
                            e.title,
                            e.status,
                            e.progress,
                            e.issues_count,
                            e.start_date,
                            e.end_date,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "sprints" => {
                let data = self.backend.query_sprints().await?;
                let cols = SprintRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|s| {
                        vec![
                            s.id,
                            s.name,
                            s.status,
                            s.start_date,
                            s.end_date,
                            s.goal,
                            s.issues_count,
                            s.completed,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "labels" => {
                let data = self.backend.query_labels().await?;
                let cols = LabelRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|l| vec![l.id, l.name, l.color, l.description, l.issues_count])
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "milestones" => {
                let data = self.backend.query_milestones().await?;
                let cols = MilestoneRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|m| {
                        vec![
                            m.id,
                            m.title,
                            m.status,
                            m.due_date,
                            m.progress,
                            m.issues_open,
                            m.issues_closed,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "comments" => {
                let data = self.backend.query_comments(None).await?;
                let cols = CommentRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|c| vec![c.id, c.issue_id, c.author, c.body, c.created_at])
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

#[async_trait]
impl<B: ProjectsBackend> QueryEngine for Pql<B> {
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
        None // Project management is system-based, not path-based
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_pql() -> Pql<MockProjectsBackend> {
        let backend = MockProjectsBackend::new();
        Pql::new(backend)
    }

    #[test]
    fn test_parse_select_issues() {
        let pql = setup_pql();
        let result = pql.parse("SELECT * FROM issues");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_with_where() {
        let pql = setup_pql();
        let result = pql.parse("SELECT * FROM issues WHERE status = 'Open'");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_epics() {
        let pql = setup_pql();
        let result = pql.parse("SELECT * FROM epics");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_sprints() {
        let pql = setup_pql();
        let result = pql.parse("SELECT * FROM sprints WHERE status = 'Active'");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_labels() {
        let pql = setup_pql();
        let result = pql.parse("SELECT * FROM labels");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_milestones() {
        let pql = setup_pql();
        let result = pql.parse("SELECT * FROM milestones");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_comments() {
        let pql = setup_pql();
        let result = pql.parse("SELECT * FROM comments");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_with_limit() {
        let pql = setup_pql();
        let result = pql.parse("SELECT * FROM issues LIMIT 10");
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_execute_select_issues() {
        let pql = setup_pql();
        let result = pql.execute("SELECT * FROM issues").await;
        assert!(result.is_ok());

        let query_result = result.unwrap();
        assert_eq!(query_result.columns.len(), 9);
        assert!(query_result.rows.len() > 0);
    }

    #[tokio::test]
    async fn test_execute_select_epics() {
        let pql = setup_pql();
        let result = pql.execute("SELECT * FROM epics").await;
        assert!(result.is_ok());

        let query_result = result.unwrap();
        assert_eq!(query_result.columns.len(), 7);
        assert!(query_result.rows.len() > 0);
    }

    #[tokio::test]
    async fn test_execute_select_sprints() {
        let pql = setup_pql();
        let result = pql.execute("SELECT * FROM sprints").await;
        assert!(result.is_ok());

        let query_result = result.unwrap();
        assert_eq!(query_result.columns.len(), 8);
        assert!(query_result.rows.len() > 0);
    }

    #[tokio::test]
    async fn test_execute_select_labels() {
        let pql = setup_pql();
        let result = pql.execute("SELECT * FROM labels").await;
        assert!(result.is_ok());

        let query_result = result.unwrap();
        assert_eq!(query_result.columns.len(), 5);
        assert!(query_result.rows.len() > 0);
    }

    #[tokio::test]
    async fn test_execute_select_milestones() {
        let pql = setup_pql();
        let result = pql.execute("SELECT * FROM milestones").await;
        assert!(result.is_ok());

        let query_result = result.unwrap();
        assert_eq!(query_result.columns.len(), 7);
        assert!(query_result.rows.len() > 0);
    }

    #[tokio::test]
    async fn test_execute_select_comments() {
        let pql = setup_pql();
        let result = pql.execute("SELECT * FROM comments").await;
        assert!(result.is_ok());

        let query_result = result.unwrap();
        assert_eq!(query_result.columns.len(), 5);
        assert!(query_result.rows.len() > 0);
    }

    #[tokio::test]
    async fn test_execute_select_with_limit() {
        let pql = setup_pql();
        let result = pql.execute("SELECT * FROM issues LIMIT 2").await;
        assert!(result.is_ok());

        let query_result = result.unwrap();
        assert_eq!(query_result.rows.len(), 2);
    }

    #[tokio::test]
    async fn test_execute_unknown_table() {
        let pql = setup_pql();
        let result = pql.execute("SELECT * FROM unknown_table").await;
        assert!(result.is_err());

        if let Err(QlError::UnknownTable(table)) = result {
            assert_eq!(table, "unknown_table");
        } else {
            panic!("Expected UnknownTable error");
        }
    }

    #[test]
    fn test_validate_valid_query() {
        let pql = setup_pql();
        let result = pql.validate("SELECT * FROM issues");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_invalid_query() {
        let pql = setup_pql();
        let result = pql.validate("INVALID QUERY");
        assert!(result.is_err());
    }

    #[test]
    fn test_backend_reference() {
        let pql = setup_pql();
        let _backend = pql.backend();
        // Just ensure we can get a reference to the backend
    }

    #[tokio::test]
    async fn test_query_engine_trait_execute() {
        let pql = setup_pql();
        let engine: &dyn QueryEngine = &pql;
        let result = engine.execute("SELECT * FROM issues").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_query_engine_trait_execute_with_options() {
        let pql = setup_pql();
        let engine: &dyn QueryEngine = &pql;
        let options = QueryOptions::default();
        let result = engine.execute_with_options("SELECT * FROM issues", options).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_query_engine_trait_validate() {
        let pql = setup_pql();
        let engine: &dyn QueryEngine = &pql;
        let result = engine.validate("SELECT * FROM issues");
        assert!(result.is_ok());
    }

    #[test]
    fn test_query_engine_trait_path() {
        let pql = setup_pql();
        let engine: &dyn QueryEngine = &pql;
        assert!(engine.path().is_none());
    }
}
