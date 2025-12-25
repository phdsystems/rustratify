//! KQL - Kubernetes Query Language
//!
//! SQL-like queries for Kubernetes resources.
//!
//! # Example
//!
//! ```rust,ignore
//! use kql::{Kql, QueryEngine};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let kql = Kql::new()?;
//!
//!     // Query pods
//!     let result = kql.execute("SELECT * FROM pods WHERE namespace = 'default'").await?;
//!     println!("{:?}", result);
//!
//!     // Scale a deployment
//!     kql.execute("SCALE DEPLOYMENT myapp IN NAMESPACE default TO 3").await?;
//!
//!     Ok(())
//! }
//! ```

mod backend;
mod rows;

pub use backend::{KubectlBackend, KubernetesBackend};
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

/// KQL query engine for Kubernetes operations
pub struct Kql {
    backend: KubectlBackend,
}

impl Kql {
    /// Create a new KQL instance
    ///
    /// This verifies that kubectl is available on the system.
    pub fn new() -> Result<Self> {
        let backend = KubectlBackend::new()?;
        Ok(Self { backend })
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

            // Kubernetes write operations
            ApplyResource(s) => {
                let result = self.backend.apply_resource(&s.file).await?;
                Ok(write_result(result))
            }

            DeleteResource(s) => {
                let result = self.backend.delete_resource(
                    &s.name,
                    &s.kind,
                    s.namespace.as_deref()
                ).await?;
                Ok(write_result(result))
            }

            ScaleDeployment(s) => {
                let namespace = s.namespace.as_deref().unwrap_or("default");
                let result = self.backend.scale_deployment(
                    &s.name,
                    namespace,
                    s.replicas as u32
                ).await?;
                Ok(write_result(result))
            }

            RestartDeployment(s) => {
                let namespace = s.namespace.as_deref().unwrap_or("default");
                let result = self.backend.restart_deployment(&s.name, namespace).await?;
                Ok(write_result(result))
            }

            GetPodLogs(s) => {
                let namespace = s.namespace.as_deref().unwrap_or("default");
                let logs = self.backend.get_pod_logs(
                    &s.name,
                    namespace,
                    s.container.as_deref(),
                    s.tail.map(|t| t as u32)
                ).await?;
                Ok(write_result(logs))
            }

            ExecPod(s) => {
                let namespace = s.namespace.as_deref().unwrap_or("default");
                let output = self.backend.exec_pod(
                    &s.name,
                    namespace,
                    s.container.as_deref(),
                    &s.command
                ).await?;
                Ok(write_result(output))
            }

            DescribeResource(s) => {
                // For describe, we'll use kubectl describe command directly
                let mut args = vec!["describe".to_string(), s.kind.clone(), s.name.clone()];
                if let Some(ns) = s.namespace {
                    args.push("-n".to_string());
                    args.push(ns);
                }
                let result = self.backend.run_kubectl_cmd(&args).await?;
                Ok(write_result(result))
            }

            RolloutUndo(s) => {
                // For rollout undo, we'll use kubectl rollout undo command directly
                let namespace = s.namespace.as_deref().unwrap_or("default");
                let mut args = vec![
                    "rollout".to_string(),
                    "undo".to_string(),
                    "deployment".to_string(),
                    s.name.clone(),
                    "-n".to_string(),
                    namespace.to_string()
                ];
                if let Some(rev) = s.revision {
                    args.push(format!("--to-revision={}", rev));
                }
                let result = self.backend.run_kubectl_cmd(&args).await?;
                Ok(write_result(result))
            }

            // Other operations not supported by KQL
            _ => Err(QlError::Other("Operation not supported by KQL".into())),
        }
    }

    async fn execute_select(&self, stmt: &ql_core::SelectStatement) -> Result<QueryResult> {
        let table = stmt.table.to_lowercase();

        // Extract namespace from WHERE clause if present
        let namespace = self.extract_namespace_filter(stmt);

        let (columns, rows): (Vec<String>, Vec<Vec<String>>) = match table.as_str() {
            "pods" => {
                let data = self.backend.query_pods(namespace.as_deref()).await?;
                let cols = vec![
                    "name", "namespace", "status", "ready", "restarts", "age", "node", "ip",
                ];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|p| {
                        vec![
                            p.name,
                            p.namespace,
                            p.status,
                            p.ready,
                            p.restarts,
                            p.age,
                            p.node,
                            p.ip,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "services" | "svc" => {
                let data = self.backend.query_services(namespace.as_deref()).await?;
                let cols = vec![
                    "name", "namespace", "type", "cluster_ip", "external_ip", "ports", "age",
                ];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|s| {
                        vec![
                            s.name,
                            s.namespace,
                            s.type_,
                            s.cluster_ip,
                            s.external_ip,
                            s.ports,
                            s.age,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "deployments" | "deploy" => {
                let data = self.backend.query_deployments(namespace.as_deref()).await?;
                let cols = vec![
                    "name", "namespace", "ready", "up_to_date", "available", "age",
                ];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|d| {
                        vec![
                            d.name,
                            d.namespace,
                            d.ready,
                            d.up_to_date,
                            d.available,
                            d.age,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "statefulsets" | "sts" => {
                let data = self.backend.query_statefulsets(namespace.as_deref()).await?;
                let cols = vec!["name", "namespace", "ready", "age"];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|s| {
                        vec![s.name, s.namespace, s.ready, s.age]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "configmaps" | "cm" => {
                let data = self.backend.query_configmaps(namespace.as_deref()).await?;
                let cols = vec!["name", "namespace", "data_count", "age"];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|c| {
                        vec![c.name, c.namespace, c.data_count, c.age]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "secrets" => {
                let data = self.backend.query_secrets(namespace.as_deref()).await?;
                let cols = vec!["name", "namespace", "type", "data_count", "age"];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|s| {
                        vec![s.name, s.namespace, s.type_, s.data_count, s.age]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "namespaces" | "ns" => {
                let data = self.backend.query_namespaces().await?;
                let cols = vec!["name", "status", "age"];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|n| {
                        vec![n.name, n.status, n.age]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "nodes" | "no" => {
                let data = self.backend.query_nodes().await?;
                let cols = vec!["name", "status", "roles", "age", "version"];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|n| {
                        vec![n.name, n.status, n.roles, n.age, n.version]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "ingresses" | "ing" => {
                let data = self.backend.query_ingresses(namespace.as_deref()).await?;
                let cols = vec!["name", "namespace", "class", "hosts", "address", "ports", "age"];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|i| {
                        vec![
                            i.name,
                            i.namespace,
                            i.class,
                            i.hosts,
                            i.address,
                            i.ports,
                            i.age,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "jobs" => {
                let data = self.backend.query_jobs(namespace.as_deref()).await?;
                let cols = vec!["name", "namespace", "completions", "duration", "age"];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|j| {
                        vec![j.name, j.namespace, j.completions, j.duration, j.age]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "cronjobs" | "cj" => {
                let data = self.backend.query_cronjobs(namespace.as_deref()).await?;
                let cols = vec![
                    "name", "namespace", "schedule", "suspend", "active", "last_schedule", "age",
                ];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|c| {
                        vec![
                            c.name,
                            c.namespace,
                            c.schedule,
                            c.suspend,
                            c.active,
                            c.last_schedule,
                            c.age,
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

    /// Extract namespace filter from WHERE clause
    fn extract_namespace_filter(&self, stmt: &ql_core::SelectStatement) -> Option<String> {
        if let Some(ref where_clause) = stmt.where_clause {
            self.extract_namespace_from_expr(where_clause)
        } else {
            None
        }
    }

    /// Recursively search for namespace filter in expression
    fn extract_namespace_from_expr(&self, expr: &ql_core::Expression) -> Option<String> {
        use ql_core::{CompareOp, Expression, Value};

        match expr {
            Expression::Comparison { left, op, right } => {
                if let Expression::Column(col) = left.as_ref() {
                    if col == "namespace" && *op == CompareOp::Eq {
                        if let Expression::Literal(Value::String(ns)) = right.as_ref() {
                            return Some(ns.clone());
                        }
                    }
                }
                None
            }
            Expression::Binary { left, op: _, right } => {
                // Try left side first, then right
                self.extract_namespace_from_expr(left)
                    .or_else(|| self.extract_namespace_from_expr(right))
            }
            _ => None,
        }
    }
}

#[async_trait]
impl QueryEngine for Kql {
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
        None // Kubernetes is cluster-based, not path-based
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_select_pods() {
        let kql = Kql::new();
        if let Ok(kql) = kql {
            let result = kql.parse("SELECT * FROM pods");
            assert!(result.is_ok());
        }
    }

    #[test]
    fn test_parse_select_with_namespace() {
        let kql = Kql::new();
        if let Ok(kql) = kql {
            let result = kql.parse("SELECT * FROM pods WHERE namespace = 'default'");
            assert!(result.is_ok());
        }
    }

    #[test]
    fn test_parse_select_services() {
        let kql = Kql::new();
        if let Ok(kql) = kql {
            let result = kql.parse("SELECT * FROM services");
            assert!(result.is_ok());
        }
    }

    #[test]
    fn test_parse_select_deployments() {
        let kql = Kql::new();
        if let Ok(kql) = kql {
            let result = kql.parse("SELECT * FROM deployments WHERE namespace = 'production'");
            assert!(result.is_ok());
        }
    }
}
