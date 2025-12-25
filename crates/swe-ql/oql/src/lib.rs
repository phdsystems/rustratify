//! OQL - Observability Query Language
//!
//! SQL-like queries for observability data: metrics, logs, traces, and alerts.
//!
//! # Example
//!
//! ```rust,ignore
//! use oql::{Oql, QueryEngine};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let oql = Oql::new(backend)?;
//!
//!     // Query metrics
//!     let result = oql.execute("SELECT * FROM metrics WHERE name LIKE 'http_%'").await?;
//!     println!("{:?}", result);
//!
//!     // Query logs
//!     let result = oql.execute("SELECT * FROM logs WHERE level = 'error' LIMIT 100").await?;
//!     println!("{:?}", result);
//!
//!     // Create alert
//!     oql.execute("CREATE ALERT high_error_rate WHEN error_rate > 0.05 SEVERITY critical").await?;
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
fn write_result(message: String) -> QueryResult {
    QueryResult {
        columns: vec!["result".to_string()],
        rows: vec![vec![message]],
        stats: QueryStats::default(),
    }
}

/// OQL query engine for observability operations
pub struct Oql<B: ObservabilityBackend> {
    backend: B,
}

impl<B: ObservabilityBackend> Oql<B> {
    /// Create a new OQL instance with a custom backend
    pub fn new(backend: B) -> Self {
        Self { backend }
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
            CreateAlert(a) => self.execute_create_alert(&a).await,
            AckAlert(a) => self.execute_ack_alert(&a).await,
            SilenceAlert(s) => self.execute_silence_alert(&s).await,
            QueryMetrics(q) => self.execute_query_metrics(&q).await,
            _ => Err(QlError::Other("Operation not supported by OQL".into())),
        }
    }

    async fn execute_create_alert(&self, stmt: &ql_core::CreateAlertStatement) -> Result<QueryResult> {
        let alert = AlertDefinition {
            name: stmt.name.clone(),
            query: "".to_string(), // Not provided in the AST
            condition: stmt.condition.clone(),
            threshold: 0.0, // Not provided in the AST
            severity: stmt.severity.clone(),
            message: stmt.message.clone().unwrap_or_else(|| format!("Alert: {}", stmt.name)),
        };

        self.backend.create_alert(&alert).await?;

        Ok(write_result(format!(
            "Alert '{}' created with severity '{}'",
            stmt.name, stmt.severity
        )))
    }

    async fn execute_ack_alert(&self, stmt: &ql_core::AckAlertStatement) -> Result<QueryResult> {
        self.backend.acknowledge_alert(&stmt.alert_id).await?;

        let message = if let Some(msg) = &stmt.message {
            format!("Alert '{}' acknowledged: {}", stmt.alert_id, msg)
        } else {
            format!("Alert '{}' acknowledged", stmt.alert_id)
        };

        Ok(write_result(message))
    }

    async fn execute_silence_alert(&self, stmt: &ql_core::SilenceAlertStatement) -> Result<QueryResult> {
        self.backend.silence_alert(&stmt.alert_id, &stmt.duration).await?;

        Ok(write_result(format!(
            "Alert '{}' silenced for {}",
            stmt.alert_id, stmt.duration
        )))
    }

    async fn execute_query_metrics(&self, _stmt: &ql_core::QueryMetricsStatement) -> Result<QueryResult> {
        // For QueryMetrics, we'll use the query_metrics backend method with appropriate filters
        // In a real implementation, we'd parse the query string and build proper filters
        let data = self.backend.query_metrics(None).await?;

        let columns = vec!["name", "type", "value", "labels", "timestamp"];
        let rows: Vec<Vec<String>> = data
            .into_iter()
            .map(|m| {
                vec![
                    m.name,
                    m.metric_type,
                    m.value.to_string(),
                    serde_json::to_string(&m.labels).unwrap_or_default(),
                    m.timestamp,
                ]
            })
            .collect();

        Ok(QueryResult {
            columns: columns.into_iter().map(String::from).collect(),
            rows,
            stats: QueryStats::default(),
        })
    }

    async fn execute_select(&self, stmt: &ql_core::SelectStatement) -> Result<QueryResult> {
        let table = stmt.table.to_lowercase();

        let (columns, rows): (Vec<String>, Vec<Vec<String>>) = match table.as_str() {
            "metrics" => {
                let data = self.backend.query_metrics(None).await?;
                let cols = vec!["name", "type", "value", "labels", "timestamp"];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|m| {
                        vec![
                            m.name,
                            m.metric_type,
                            m.value.to_string(),
                            serde_json::to_string(&m.labels).unwrap_or_default(),
                            m.timestamp,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "logs" => {
                let data = self.backend.query_logs(None).await?;
                let cols = vec!["timestamp", "level", "message", "source", "trace_id", "span_id"];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|l| {
                        vec![
                            l.timestamp,
                            l.level,
                            l.message,
                            l.source,
                            l.trace_id.unwrap_or_default(),
                            l.span_id.unwrap_or_default(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "traces" => {
                let data = self.backend.query_traces(None).await?;
                let cols = vec![
                    "trace_id",
                    "span_id",
                    "parent_span_id",
                    "operation",
                    "service",
                    "duration_ms",
                    "status",
                    "timestamp",
                ];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|t| {
                        vec![
                            t.trace_id,
                            t.span_id,
                            t.parent_span_id.unwrap_or_default(),
                            t.operation,
                            t.service,
                            t.duration_ms.to_string(),
                            t.status,
                            t.timestamp,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "spans" => {
                let data = self.backend.query_spans(None).await?;
                let cols = vec![
                    "span_id",
                    "trace_id",
                    "operation",
                    "service",
                    "start_time",
                    "duration_ms",
                    "status",
                    "tags",
                ];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|s| {
                        vec![
                            s.span_id,
                            s.trace_id,
                            s.operation,
                            s.service,
                            s.start_time,
                            s.duration_ms.to_string(),
                            s.status,
                            serde_json::to_string(&s.tags).unwrap_or_default(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "alerts" => {
                let data = self.backend.query_alerts(None).await?;
                let cols = vec![
                    "name",
                    "severity",
                    "status",
                    "message",
                    "source",
                    "fired_at",
                    "resolved_at",
                ];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|a| {
                        vec![
                            a.name,
                            a.severity,
                            a.status,
                            a.message,
                            a.source,
                            a.fired_at,
                            a.resolved_at.unwrap_or_default(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "dashboards" => {
                let data = self.backend.query_dashboards().await?;
                let cols = vec!["id", "name", "description", "panels_count", "created_at", "updated_at"];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|d| {
                        vec![
                            d.id,
                            d.name,
                            d.description,
                            d.panels_count.to_string(),
                            d.created_at,
                            d.updated_at,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "services" => {
                let data = self.backend.query_services().await?;
                let cols = vec![
                    "name",
                    "status",
                    "request_rate",
                    "error_rate",
                    "latency_p50",
                    "latency_p99",
                ];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|s| {
                        vec![
                            s.name,
                            s.status,
                            s.request_rate.to_string(),
                            s.error_rate.to_string(),
                            s.latency_p50.to_string(),
                            s.latency_p99.to_string(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "health_checks" => {
                let data = self.backend.query_health_checks().await?;
                let cols = vec![
                    "name",
                    "target",
                    "status",
                    "latency_ms",
                    "last_check",
                    "consecutive_failures",
                ];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|h| {
                        vec![
                            h.name,
                            h.target,
                            h.status,
                            h.latency_ms.to_string(),
                            h.last_check,
                            h.consecutive_failures.to_string(),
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

impl Oql<MockObservabilityBackend> {
    /// Create a new OQL instance with a mock backend for testing and development
    pub fn mock() -> Self {
        Self::new(MockObservabilityBackend::new())
    }
}

#[async_trait]
impl<B: ObservabilityBackend> QueryEngine for Oql<B> {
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
        None // Observability is system-wide, not path-based
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_constructor() {
        let oql = Oql::mock();
        let result = oql.parse("SELECT * FROM metrics");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_metrics() {
        let oql = Oql::mock();
        let result = oql.parse("SELECT * FROM metrics");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_logs() {
        let oql = Oql::mock();
        let result = oql.parse("SELECT * FROM logs WHERE level = 'error'");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_traces() {
        let oql = Oql::mock();
        let result = oql.parse("SELECT * FROM traces LIMIT 100");
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_execute_select_metrics() {
        let oql = Oql::mock();
        let result = oql.execute("SELECT * FROM metrics").await;
        assert!(result.is_ok());
        let query_result = result.unwrap();
        assert_eq!(query_result.columns.len(), 5);
        assert!(query_result.rows.len() >= 1);
    }

    #[tokio::test]
    async fn test_execute_select_logs() {
        let oql = Oql::mock();
        let result = oql.execute("SELECT * FROM logs").await;
        assert!(result.is_ok());
        let query_result = result.unwrap();
        assert_eq!(query_result.columns.len(), 6);
        assert!(query_result.rows.len() >= 1);
    }

    #[tokio::test]
    async fn test_execute_select_alerts() {
        let oql = Oql::mock();
        let result = oql.execute("SELECT * FROM alerts").await;
        assert!(result.is_ok());
        let query_result = result.unwrap();
        assert_eq!(query_result.columns.len(), 7);
        assert!(query_result.rows.len() >= 1);
    }

    #[tokio::test]
    async fn test_execute_select_services() {
        let oql = Oql::mock();
        let result = oql.execute("SELECT * FROM services").await;
        assert!(result.is_ok());
        let query_result = result.unwrap();
        assert_eq!(query_result.columns.len(), 6);
        assert!(query_result.rows.len() >= 1);
    }

    #[tokio::test]
    async fn test_mock_backend_create_alert() {
        let backend = MockObservabilityBackend::new();
        let alert = AlertDefinition {
            name: "test_alert".to_string(),
            query: "error_rate > 0.05".to_string(),
            condition: "error_rate > 0.05".to_string(),
            threshold: 0.05,
            severity: "critical".to_string(),
            message: "Error rate too high".to_string(),
        };
        let result = backend.create_alert(&alert).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_mock_backend_create_alert_validation() {
        let backend = MockObservabilityBackend::new();
        let alert = AlertDefinition {
            name: "".to_string(),
            query: "".to_string(),
            condition: "".to_string(),
            threshold: 0.0,
            severity: "critical".to_string(),
            message: "".to_string(),
        };
        let result = backend.create_alert(&alert).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_backend_acknowledge_alert() {
        let backend = MockObservabilityBackend::new();
        let result = backend.acknowledge_alert("alert-123").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_mock_backend_silence_alert() {
        let backend = MockObservabilityBackend::new();
        let result = backend.silence_alert("alert-123", "1h").await;
        assert!(result.is_ok());
    }
}
