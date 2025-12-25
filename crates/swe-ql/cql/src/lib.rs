//! CQL - CI/CD Query Language
//!
//! SQL-like queries for CI/CD pipelines, builds, jobs, and deployments.
//!
//! # Example
//!
//! ```rust,ignore
//! use cql::{Cql, QueryEngine, MockCicdBackend};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let backend = MockCicdBackend::new();
//!     let cql = Cql::new(backend);
//!
//!     // Query pipelines
//!     let result = cql.execute("SELECT * FROM pipelines WHERE status = 'running'").await?;
//!     println!("{:?}", result);
//!
//!     // Query builds
//!     let result = cql.execute("SELECT * FROM builds WHERE status = 'failed'").await?;
//!     println!("{:?}", result);
//!
//!     // Query jobs
//!     let result = cql.execute("SELECT * FROM jobs WHERE stage = 'test'").await?;
//!     println!("{:?}", result);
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

/// CQL query engine for CI/CD operations
pub struct Cql<B: CicdBackend> {
    backend: B,
}

impl<B: CicdBackend> Cql<B> {
    /// Create a new CQL instance with a custom backend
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
            // CI/CD operations would go here once they're added to the AST
            // For now, we only support SELECT queries
            _ => Err(QlError::Other("Operation not supported by CQL".into())),
        }
    }

    async fn execute_select(&self, stmt: &ql_core::SelectStatement) -> Result<QueryResult> {
        let table = stmt.table.to_lowercase();

        let (columns, rows): (Vec<String>, Vec<Vec<String>>) = match table.as_str() {
            "pipelines" => {
                let data = self.backend.query_pipelines(None).await?;
                let cols = PipelineRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|p| {
                        vec![
                            p.id,
                            p.name,
                            p.status,
                            p.branch,
                            p.last_run,
                            p.duration,
                            p.stages.to_string(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "builds" => {
                let data = self.backend.query_builds(None).await?;
                let cols = BuildRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|b| {
                        vec![
                            b.id,
                            b.pipeline_id,
                            b.number.to_string(),
                            b.status,
                            b.commit,
                            b.author,
                            b.started_at,
                            b.duration,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "jobs" => {
                let data = self.backend.query_jobs(None).await?;
                let cols = JobRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|j| {
                        vec![
                            j.id,
                            j.build_id,
                            j.name,
                            j.status,
                            j.stage,
                            j.runner,
                            j.started_at,
                            j.duration,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "artifacts" => {
                let data = self.backend.query_artifacts(None).await?;
                let cols = ArtifactRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|a| {
                        vec![
                            a.id,
                            a.build_id,
                            a.name,
                            a.path,
                            a.size,
                            a.expires_at,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "deployments" => {
                let data = self.backend.query_deployments(None).await?;
                let cols = DeploymentRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|d| {
                        vec![
                            d.id,
                            d.environment,
                            d.status,
                            d.version,
                            d.deployed_by,
                            d.deployed_at,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "environments" => {
                let data = self.backend.query_environments().await?;
                let cols = EnvironmentRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|e| {
                        vec![
                            e.name,
                            e.status,
                            e.url,
                            e.last_deployment,
                            e.auto_deploy.to_string(),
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

impl Cql<MockCicdBackend> {
    /// Create a new CQL instance with the mock backend for testing
    pub fn mock() -> Self {
        Self::new(MockCicdBackend::new())
    }
}

#[async_trait]
impl<B: CicdBackend> QueryEngine for Cql<B> {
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
        None // CI/CD is service-based, not path-based
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_cql() -> Cql<MockCicdBackend> {
        Cql::new(MockCicdBackend::new())
    }

    #[test]
    fn test_mock_constructor() {
        let cql = Cql::mock();
        assert!(cql.validate("SELECT * FROM pipelines").is_ok());
    }

    #[test]
    fn test_parse_select_pipelines() {
        let cql = create_cql();
        let result = cql.parse("SELECT * FROM pipelines");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_builds() {
        let cql = create_cql();
        let result = cql.parse("SELECT * FROM builds");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_jobs() {
        let cql = create_cql();
        let result = cql.parse("SELECT * FROM jobs WHERE status = 'running'");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_deployments() {
        let cql = create_cql();
        let result = cql.parse("SELECT * FROM deployments WHERE environment = 'production'");
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_execute_select_pipelines() {
        let cql = create_cql();
        let result = cql.execute("SELECT * FROM pipelines").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 7);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_builds() {
        let cql = create_cql();
        let result = cql.execute("SELECT * FROM builds").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 8);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_jobs() {
        let cql = create_cql();
        let result = cql.execute("SELECT * FROM jobs").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 8);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_artifacts() {
        let cql = create_cql();
        let result = cql.execute("SELECT * FROM artifacts").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 6);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_deployments() {
        let cql = create_cql();
        let result = cql.execute("SELECT * FROM deployments").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 6);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_environments() {
        let cql = create_cql();
        let result = cql.execute("SELECT * FROM environments").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 5);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_select_with_limit() {
        let cql = create_cql();
        let result = cql.execute("SELECT * FROM pipelines LIMIT 2").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.rows.len(), 2);
    }

    #[tokio::test]
    async fn test_unknown_table() {
        let cql = create_cql();
        let result = cql.execute("SELECT * FROM unknown_table").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_validate_query() {
        let cql = create_cql();
        assert!(cql.validate("SELECT * FROM pipelines").is_ok());
        assert!(cql.validate("SELECT * FROM builds WHERE status = 'failed'").is_ok());
        assert!(cql.validate("INVALID QUERY").is_err());
    }

    #[tokio::test]
    async fn test_mock_data_variety() {
        let cql = create_cql();

        // Test pipelines have different statuses
        let result = cql.execute("SELECT * FROM pipelines").await.unwrap();
        let statuses: Vec<String> = result.rows.iter().map(|r| r[2].clone()).collect();
        assert!(statuses.contains(&"success".to_string()));
        assert!(statuses.contains(&"running".to_string()));
        assert!(statuses.contains(&"failed".to_string()));

        // Test builds have different statuses
        let result = cql.execute("SELECT * FROM builds").await.unwrap();
        let statuses: Vec<String> = result.rows.iter().map(|r| r[3].clone()).collect();
        assert!(statuses.contains(&"success".to_string()));
        assert!(statuses.contains(&"running".to_string()));
        assert!(statuses.contains(&"failed".to_string()));

        // Test environments include auto_deploy settings
        let result = cql.execute("SELECT * FROM environments").await.unwrap();
        let auto_deploy_values: Vec<String> = result.rows.iter().map(|r| r[4].clone()).collect();
        assert!(auto_deploy_values.contains(&"true".to_string()));
        assert!(auto_deploy_values.contains(&"false".to_string()));
    }

    #[tokio::test]
    async fn test_mock_backend_trigger_pipeline() {
        let backend = MockCicdBackend::new();
        let result = backend.trigger_pipeline("pipeline-1", Some("main")).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_mock_backend_trigger_pipeline_validation() {
        let backend = MockCicdBackend::new();
        let result = backend.trigger_pipeline("", None).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_backend_cancel_build() {
        let backend = MockCicdBackend::new();
        let result = backend.cancel_build("build-101").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_mock_backend_retry_job() {
        let backend = MockCicdBackend::new();
        let result = backend.retry_job("job-1001").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_mock_backend_approve_deployment() {
        let backend = MockCicdBackend::new();
        let result = backend.approve_deployment("deploy-301").await;
        assert!(result.is_ok());
    }
}
