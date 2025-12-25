//! DQL - Docker Query Language
//!
//! SQL-like queries for Docker containers, images, volumes, and networks.
//!
//! # Example
//!
//! ```rust,ignore
//! use dql::{Dql, QueryEngine};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let dql = Dql::new()?;
//!
//!     // Query containers
//!     let result = dql.execute("SELECT * FROM containers WHERE status = 'running'").await?;
//!     println!("{:?}", result);
//!
//!     // Stop a container
//!     dql.execute("STOP CONTAINER myapp").await?;
//!
//!     Ok(())
//! }
//! ```

mod backend;
mod rows;

pub use backend::DockerCliBackend;
pub use rows::*;

use async_trait::async_trait;
use ql_api::{QlError, QueryEngine, QueryOptions, QueryResult, QueryStats, Result};
use ql_core::{Lexer, Parser, Statement};
use ql_spi::DockerBackend;
use std::path::Path;

/// Helper to create a write result as QueryResult
fn write_result(message: String) -> QueryResult {
    QueryResult {
        columns: vec!["result".to_string()],
        rows: vec![vec![message]],
        stats: QueryStats::default(),
    }
}

/// DQL query engine for Docker operations
pub struct Dql {
    backend: DockerCliBackend,
}

impl Dql {
    /// Create a new DQL instance
    ///
    /// This verifies that Docker is available on the system.
    pub fn new() -> Result<Self> {
        let backend = DockerCliBackend::new()?;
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
            StartContainer(s) => {
                self.backend.start_container(&s.name).await?;
                Ok(write_result(format!("Started container {}", s.name)))
            }
            StopContainer(s) => {
                self.backend.stop_container(&s.name).await?;
                Ok(write_result(format!("Stopped container {}", s.name)))
            }
            RestartContainer(s) => {
                self.backend.restart_container(&s.name).await?;
                Ok(write_result(format!("Restarted container {}", s.name)))
            }
            RemoveContainer(s) => {
                self.backend.remove_container(&s.name, s.force).await?;
                Ok(write_result(format!("Removed container {}", s.name)))
            }
            ExecContainer(s) => {
                let output = self.backend.exec_container(&s.name, &s.command).await?;
                Ok(write_result(output))
            }
            PullImage(s) => {
                self.backend.pull_image(&s.name).await?;
                Ok(write_result(format!("Pulled image {}", s.name)))
            }
            RemoveImage(s) => {
                self.backend.remove_image(&s.name).await?;
                Ok(write_result(format!("Removed image {}", s.name)))
            }
            BuildImage(s) => {
                self.backend
                    .build_image(&s.tag, Path::new(&s.dockerfile))
                    .await?;
                Ok(write_result(format!("Built image {}", s.tag)))
            }
            CreateVolume(s) => {
                self.backend.create_volume(&s.name).await?;
                Ok(write_result(format!("Created volume {}", s.name)))
            }
            RemoveVolume(s) => {
                self.backend.remove_volume(&s.name).await?;
                Ok(write_result(format!("Removed volume {}", s.name)))
            }
            CreateNetwork(s) => {
                let driver = s.driver.as_deref().unwrap_or("bridge");
                self.backend.create_network(&s.name, driver).await?;
                Ok(write_result(format!("Created network {}", s.name)))
            }
            RemoveNetwork(s) => {
                self.backend.remove_network(&s.name).await?;
                Ok(write_result(format!("Removed network {}", s.name)))
            }
            ComposeUp(s) => {
                self.backend
                    .compose_up(Path::new(&s.file), s.detach)
                    .await?;
                Ok(write_result(format!("Started compose stack {}", s.file)))
            }
            ComposeDown(s) => {
                self.backend.compose_down(Path::new(&s.file)).await?;
                Ok(write_result(format!("Stopped compose stack {}", s.file)))
            }
            ComposeRestart(s) => {
                let file = s.file.as_deref().unwrap_or("docker-compose.yml");
                self.backend
                    .compose_restart(Path::new(file), s.service.as_deref())
                    .await?;
                Ok(write_result("Restarted compose services".to_string()))
            }
            // Non-Docker operations are not supported
            _ => Err(QlError::Other("Operation not supported by DQL".into())),
        }
    }

    async fn execute_select(&self, stmt: &ql_core::SelectStatement) -> Result<QueryResult> {
        let table = stmt.table.to_lowercase();

        let (columns, rows): (Vec<String>, Vec<Vec<String>>) = match table.as_str() {
            "containers" => {
                let data = self.backend.query_containers(None).await?;
                let cols = vec![
                    "id", "name", "image", "status", "state", "ports", "created",
                ];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|c| {
                        vec![
                            c.id,
                            c.name,
                            c.image,
                            c.status,
                            c.state,
                            c.ports.join(","),
                            c.created,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "images" => {
                let data = self.backend.query_images(None).await?;
                let cols = vec!["id", "repository", "tag", "size", "created", "dangling"];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|i| {
                        vec![
                            i.id,
                            i.repository,
                            i.tag,
                            i.size.to_string(),
                            i.created,
                            i.dangling.to_string(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "volumes" => {
                let data = self.backend.query_volumes(None).await?;
                let cols = vec!["name", "driver", "mountpoint", "scope"];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|v| {
                        vec![v.name, v.driver, v.mountpoint, v.scope]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "networks" => {
                let data = self.backend.query_networks(None).await?;
                let cols = vec!["id", "name", "driver", "scope", "internal"];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|n| {
                        vec![n.id, n.name, n.driver, n.scope, n.internal.to_string()]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "services" => {
                let data = self.backend.query_services(None).await?;
                let cols = vec!["name", "image", "status", "ports", "replicas"];
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|s| {
                        vec![s.name, s.image, s.status, s.ports.join(","), s.replicas]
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

#[async_trait]
impl QueryEngine for Dql {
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
        None // Docker is system-wide, not path-based
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_select_containers() {
        let dql = Dql::new();
        if let Ok(dql) = dql {
            let result = dql.parse("SELECT * FROM containers");
            assert!(result.is_ok());
        }
    }

    #[test]
    fn test_parse_start_container() {
        let dql = Dql::new();
        if let Ok(dql) = dql {
            let result = dql.parse("START CONTAINER myapp");
            assert!(result.is_ok());
        }
    }

    #[test]
    fn test_parse_stop_container() {
        let dql = Dql::new();
        if let Ok(dql) = dql {
            let result = dql.parse("STOP CONTAINER myapp");
            assert!(result.is_ok());
        }
    }

    #[test]
    fn test_parse_pull_image() {
        let dql = Dql::new();
        if let Ok(dql) = dql {
            // Use quoted string for image name with tag
            let result = dql.parse("PULL IMAGE 'nginx:latest'");
            assert!(result.is_ok());
        }
    }

    #[test]
    fn test_parse_compose_up() {
        let dql = Dql::new();
        if let Ok(dql) = dql {
            let result = dql.parse("COMPOSE UP './docker-compose.yml'");
            assert!(result.is_ok());
        }
    }
}
