//! IQL - Infrastructure Query Language
//!
//! SQL-like queries for cloud infrastructure including instances, VPCs, storage, databases, and more.
//!
//! # Example
//!
//! ```rust,ignore
//! use iql::{Iql, QueryEngine, MockInfrastructureBackend};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let backend = MockInfrastructureBackend::new();
//!     let iql = Iql::new(backend);
//!
//!     // Query instances
//!     let result = iql.execute("SELECT * FROM instances WHERE status = 'running'").await?;
//!     println!("{:?}", result);
//!
//!     // Start an instance
//!     iql.execute("START INSTANCE 'i-1234567890abcdef0'").await?;
//!
//!     // Query databases
//!     let result = iql.execute("SELECT * FROM databases").await?;
//!     println!("{:?}", result);
//!
//!     Ok(())
//! }
//! ```

mod backend;
mod rows;

pub use backend::{
    InfrastructureBackend, MockInfrastructureBackend, InstanceFilters, StorageFilters,
    DnsFilters, SecurityGroupRules, SecurityRule, OperationLog,
};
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

/// IQL query engine for infrastructure operations
pub struct Iql<B: InfrastructureBackend> {
    backend: B,
}

impl<B: InfrastructureBackend> Iql<B> {
    /// Create a new IQL instance with a custom backend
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
            StartInstance(s) => {
                self.backend.start_instance(&s.instance_id).await?;
                Ok(write_result(format!("Started instance {}", s.instance_id)))
            }
            StopInstance(s) => {
                self.backend.stop_instance(&s.instance_id).await?;
                Ok(write_result(format!("Stopped instance {}", s.instance_id)))
            }
            TerminateInstance(s) => {
                self.backend.terminate_instance(&s.instance_id).await?;
                Ok(write_result(format!("Terminated instance {}", s.instance_id)))
            }
            CreateSnapshot(s) => {
                let snapshot_id = self.backend.create_snapshot(&s.volume_id).await?;
                Ok(write_result(format!(
                    "Created snapshot {} for volume {}",
                    snapshot_id, s.volume_id
                )))
            }
            ScaleDatabase(s) => {
                self.backend
                    .scale_database(&s.database_id, &s.new_size)
                    .await?;
                Ok(write_result(format!(
                    "Scaled database {} to {}",
                    s.database_id, s.new_size
                )))
            }
            InvalidateCache(s) => {
                let pattern = s.pattern.as_deref().unwrap_or("*");
                self.backend.invalidate_cache(&s.cache_id, pattern).await?;
                Ok(write_result(format!(
                    "Invalidated cache {} with pattern '{}'",
                    s.cache_id, pattern
                )))
            }
            // Non-infrastructure operations are not supported
            _ => Err(QlError::Other("Operation not supported by IQL".into())),
        }
    }

    async fn execute_select(&self, stmt: &ql_core::SelectStatement) -> Result<QueryResult> {
        let table = stmt.table.to_lowercase();

        let (columns, rows): (Vec<String>, Vec<Vec<String>>) = match table.as_str() {
            "instances" => {
                let data = self.backend.query_instances(None).await?;
                let cols = InstanceRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|i| {
                        vec![
                            i.id,
                            i.name,
                            i.instance_type,
                            i.status,
                            i.public_ip.unwrap_or_else(|| "N/A".to_string()),
                            i.private_ip.unwrap_or_else(|| "N/A".to_string()),
                            i.region,
                            i.zone.unwrap_or_else(|| "N/A".to_string()),
                            i.created_at,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "vpcs" => {
                let data = self.backend.query_vpcs().await?;
                let cols = VpcRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|v| {
                        vec![
                            v.id,
                            v.name,
                            v.cidr,
                            v.status,
                            v.region,
                            v.is_default.to_string(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "subnets" => {
                let data = self.backend.query_subnets(None).await?;
                let cols = SubnetRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|s| {
                        vec![
                            s.id,
                            s.name,
                            s.vpc_id,
                            s.cidr,
                            s.zone,
                            s.available_ips.to_string(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "security_groups" => {
                let data = self.backend.query_security_groups(None).await?;
                let cols = SecurityGroupRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|sg| {
                        vec![
                            sg.id,
                            sg.name,
                            sg.vpc_id,
                            sg.description,
                            sg.inbound_rules,
                            sg.outbound_rules,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "load_balancers" => {
                let data = self.backend.query_load_balancers().await?;
                let cols = LoadBalancerRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|lb| {
                        vec![
                            lb.id,
                            lb.name,
                            lb.lb_type,
                            lb.scheme,
                            lb.dns_name,
                            lb.status,
                            lb.listeners,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "storage" => {
                let data = self.backend.query_storage(None).await?;
                let cols = StorageRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|s| {
                        vec![
                            s.id,
                            s.name,
                            s.storage_type,
                            s.size_gb.to_string(),
                            s.status,
                            s.iops
                                .map(|i| i.to_string())
                                .unwrap_or_else(|| "N/A".to_string()),
                            s.encrypted.to_string(),
                            s.attached_to.unwrap_or_else(|| "N/A".to_string()),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "dns_records" => {
                let data = self.backend.query_dns_records(None).await?;
                let cols = DnsRecordRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|d| {
                        vec![
                            d.name,
                            d.record_type,
                            d.value,
                            d.ttl.to_string(),
                            d.zone,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "certificates" => {
                let data = self.backend.query_certificates().await?;
                let cols = CertificateRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|c| {
                        vec![
                            c.id,
                            c.domain,
                            c.status,
                            c.issuer,
                            c.expires_at,
                            c.auto_renew.to_string(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "databases" => {
                let data = self.backend.query_databases().await?;
                let cols = DatabaseRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|db| {
                        vec![
                            db.id,
                            db.name,
                            db.engine,
                            db.version,
                            db.status,
                            db.endpoint,
                            db.size,
                            db.multi_az.to_string(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "caches" => {
                let data = self.backend.query_caches().await?;
                let cols = CacheRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|c| {
                        vec![
                            c.id,
                            c.name,
                            c.engine,
                            c.node_type,
                            c.status,
                            c.endpoint,
                            c.nodes.to_string(),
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

impl Iql<MockInfrastructureBackend> {
    /// Create a new IQL instance with the mock backend for testing
    pub fn mock() -> Self {
        Self::new(MockInfrastructureBackend::new())
    }
}

#[async_trait]
impl<B: InfrastructureBackend> QueryEngine for Iql<B> {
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
        None // Infrastructure is cloud-based, not path-based
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_iql() -> Iql<MockInfrastructureBackend> {
        Iql::new(MockInfrastructureBackend::new())
    }

    #[test]
    fn test_parse_select_instances() {
        let iql = create_iql();
        let result = iql.parse("SELECT * FROM instances");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_vpcs() {
        let iql = create_iql();
        let result = iql.parse("SELECT * FROM vpcs");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_databases() {
        let iql = create_iql();
        let result = iql.parse("SELECT * FROM databases");
        assert!(result.is_ok());
    }

    // TODO: Uncomment these tests when infrastructure operations are added to ql-core parser
    // #[test]
    // fn test_parse_start_instance() {
    //     let iql = create_iql();
    //     let result = iql.parse("START INSTANCE 'i-1234567890abcdef0'");
    //     assert!(result.is_ok());
    // }

    // #[test]
    // fn test_parse_stop_instance() {
    //     let iql = create_iql();
    //     let result = iql.parse("STOP INSTANCE 'i-1234567890abcdef0'");
    //     assert!(result.is_ok());
    // }

    // #[test]
    // fn test_parse_terminate_instance() {
    //     let iql = create_iql();
    //     let result = iql.parse("TERMINATE INSTANCE 'i-1234567890abcdef0'");
    //     assert!(result.is_ok());
    // }

    // #[test]
    // fn test_parse_create_snapshot() {
    //     let iql = create_iql();
    //     let result = iql.parse("SNAPSHOT 'vol-1234567890abcdef0'");
    //     assert!(result.is_ok());
    // }

    // #[test]
    // fn test_parse_scale_database() {
    //     let iql = create_iql();
    //     let result = iql.parse("SCALE DATABASE 'mydb-instance-1' TO 'db.r5.xlarge'");
    //     assert!(result.is_ok());
    // }

    // #[test]
    // fn test_parse_invalidate_cache() {
    //     let iql = create_iql();
    //     let result = iql.parse("INVALIDATE CACHE 'my-cache' PATTERN '/users/*'");
    //     assert!(result.is_ok());
    // }

    #[tokio::test]
    async fn test_execute_select_instances() {
        let iql = create_iql();
        let result = iql.execute("SELECT * FROM instances").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 9);
        assert_eq!(result.rows.len(), 3); // Updated to 3 instances
    }

    #[tokio::test]
    async fn test_execute_select_vpcs() {
        let iql = create_iql();
        let result = iql.execute("SELECT * FROM vpcs").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 6);
        assert_eq!(result.rows.len(), 3); // Updated to 3 VPCs
    }

    #[tokio::test]
    async fn test_execute_select_databases() {
        let iql = create_iql();
        let result = iql.execute("SELECT * FROM databases").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 8);
        assert_eq!(result.rows.len(), 3); // Updated to 3 databases
    }

    // TODO: Uncomment these tests when infrastructure operations are added to ql-core parser
    // #[tokio::test]
    // async fn test_execute_start_instance() {
    //     let iql = create_iql();
    //     let result = iql.execute("START INSTANCE 'i-1234567890abcdef0'").await;
    //     assert!(result.is_ok());
    //     assert!(result.unwrap().rows[0][0].contains("Started"));
    // }

    // #[tokio::test]
    // async fn test_execute_stop_instance() {
    //     let iql = create_iql();
    //     let result = iql.execute("STOP INSTANCE 'i-1234567890abcdef0'").await;
    //     assert!(result.is_ok());
    //     assert!(result.unwrap().rows[0][0].contains("Stopped"));
    // }

    // #[tokio::test]
    // async fn test_execute_create_snapshot() {
    //     let iql = create_iql();
    //     let result = iql.execute("SNAPSHOT 'vol-1234567890abcdef0'").await;
    //     assert!(result.is_ok());
    //     assert!(result.unwrap().rows[0][0].contains("Created snapshot"));
    // }

    // #[tokio::test]
    // async fn test_execute_scale_database() {
    //     let iql = create_iql();
    //     let result = iql
    //         .execute("SCALE DATABASE 'mydb-instance-1' TO 'db.r5.xlarge'")
    //         .await;
    //     assert!(result.is_ok());
    //     assert!(result.unwrap().rows[0][0].contains("Scaled database"));
    // }

    // #[tokio::test]
    // async fn test_execute_invalidate_cache() {
    //     let iql = create_iql();
    //     let result = iql
    //         .execute("INVALIDATE CACHE 'my-cache' PATTERN '/users/*'")
    //         .await;
    //     assert!(result.is_ok());
    //     assert!(result.unwrap().rows[0][0].contains("Invalidated cache"));
    // }

    #[tokio::test]
    async fn test_validate_query() {
        let iql = create_iql();
        assert!(iql.validate("SELECT * FROM instances").is_ok());
        // TODO: Uncomment when parser supports these operations
        // assert!(iql.validate("START INSTANCE 'i-123'").is_ok());
        assert!(iql.validate("INVALID QUERY").is_err());
    }

    #[tokio::test]
    async fn test_unknown_table() {
        let iql = create_iql();
        let result = iql.execute("SELECT * FROM unknown_table").await;
        assert!(result.is_err());
    }

    #[test]
    fn test_mock_constructor() {
        let iql = Iql::mock();
        assert!(iql.validate("SELECT * FROM instances").is_ok());
    }

    #[tokio::test]
    async fn test_execute_select_subnets() {
        let iql = create_iql();
        let result = iql.execute("SELECT * FROM subnets").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 6);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_security_groups() {
        let iql = create_iql();
        let result = iql.execute("SELECT * FROM security_groups").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 6);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_load_balancers() {
        let iql = create_iql();
        let result = iql.execute("SELECT * FROM load_balancers").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 7);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_storage() {
        let iql = create_iql();
        let result = iql.execute("SELECT * FROM storage").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 8);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_dns_records() {
        let iql = create_iql();
        let result = iql.execute("SELECT * FROM dns_records").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 5);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_certificates() {
        let iql = create_iql();
        let result = iql.execute("SELECT * FROM certificates").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 6);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_caches() {
        let iql = create_iql();
        let result = iql.execute("SELECT * FROM caches").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 7);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_select_with_limit() {
        let iql = create_iql();
        let result = iql.execute("SELECT * FROM instances LIMIT 2").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.rows.len(), 2);
    }

    #[tokio::test]
    async fn test_mock_data_variety() {
        let iql = create_iql();

        // Test instances have different statuses
        let result = iql.execute("SELECT * FROM instances").await.unwrap();
        let statuses: Vec<String> = result.rows.iter().map(|r| r[3].clone()).collect();
        assert!(statuses.contains(&"running".to_string()));
        assert!(statuses.contains(&"stopped".to_string()));

        // Test VPCs include a default VPC
        let result = iql.execute("SELECT * FROM vpcs").await.unwrap();
        let is_default_values: Vec<String> = result.rows.iter().map(|r| r[5].clone()).collect();
        assert!(is_default_values.contains(&"true".to_string()));

        // Test databases have different engines
        let result = iql.execute("SELECT * FROM databases").await.unwrap();
        let engines: Vec<String> = result.rows.iter().map(|r| r[2].clone()).collect();
        assert!(engines.contains(&"postgres".to_string()));
        assert!(engines.contains(&"mysql".to_string()));

        // Test caches have different engines
        let result = iql.execute("SELECT * FROM caches").await.unwrap();
        let engines: Vec<String> = result.rows.iter().map(|r| r[2].clone()).collect();
        assert!(engines.contains(&"redis".to_string()));
        assert!(engines.contains(&"memcached".to_string()));
    }
}