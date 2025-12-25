//! VQL - Vulnerability Query Language
//!
//! SQL-like queries for security and vulnerability data.
//!
//! # Example
//!
//! ```rust,ignore
//! use vql::{Vql, QueryEngine, MockSecurityBackend};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let backend = MockSecurityBackend::new();
//!     let vql = Vql::new(backend);
//!
//!     // Query vulnerabilities
//!     let result = vql.execute("SELECT * FROM vulnerabilities WHERE severity = 'critical'").await?;
//!     println!("{:?}", result);
//!
//!     // Query CVEs
//!     let result = vql.execute("SELECT * FROM cves WHERE cvss_score > 7.0").await?;
//!     println!("{:?}", result);
//!
//!     // Query scans
//!     let result = vql.execute("SELECT * FROM scans WHERE status = 'completed'").await?;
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

/// Helper to create a write result as QueryResult
#[allow(dead_code)]
fn write_result(message: String) -> QueryResult {
    QueryResult {
        columns: vec!["result".to_string()],
        rows: vec![vec![message]],
        stats: QueryStats::default(),
    }
}

/// VQL query engine for security operations
pub struct Vql<B: SecurityBackend> {
    backend: B,
}

impl<B: SecurityBackend> Vql<B> {
    /// Create a new VQL instance with a custom backend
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

            // Security write operations
            // TODO: Uncomment when security operations are added to ql-core parser
            // Scan(s) => {
            //     let scan_id = self.backend.scan(&s.target, &s.scan_type).await?;
            //     Ok(write_result(format!("Started scan {} on target {}", scan_id, s.target)))
            // }
            //
            // SuppressVulnerability(s) => {
            //     self.backend.suppress_vulnerability(&s.vuln_id, &s.reason).await?;
            //     Ok(write_result(format!("Suppressed vulnerability {}", s.vuln_id)))
            // }
            //
            // Remediate(s) => {
            //     self.backend.remediate(&s.vuln_id, &s.action).await?;
            //     Ok(write_result(format!("Remediated vulnerability {}", s.vuln_id)))
            // }
            //
            // CreateException(s) => {
            //     self.backend.create_exception(&s.vuln_id, &s.expiry, &s.justification).await?;
            //     Ok(write_result(format!("Created exception for vulnerability {}", s.vuln_id)))
            // }

            // Other operations not supported by VQL
            _ => Err(QlError::Other("Operation not supported by VQL".into())),
        }
    }

    async fn execute_select(&self, stmt: &ql_core::SelectStatement) -> Result<QueryResult> {
        let table = stmt.table.to_lowercase();

        let (columns, rows): (Vec<String>, Vec<Vec<String>>) = match table.as_str() {
            "vulnerabilities" | "vulns" => {
                let data = self.backend.query_vulnerabilities(None).await?;
                let cols = VulnerabilityRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|v| {
                        vec![
                            v.id,
                            v.cve_id,
                            v.severity,
                            v.status,
                            v.package,
                            v.version,
                            v.fixed_version.unwrap_or_else(|| "N/A".to_string()),
                            v.discovered_at,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "cves" => {
                let data = self.backend.query_cves(None).await?;
                let cols = CveRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|c| {
                        vec![
                            c.id,
                            c.description,
                            c.severity,
                            c.cvss_score.to_string(),
                            c.published_at,
                            c.references.join(", "),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "scans" => {
                let data = self.backend.query_scans(None).await?;
                let cols = ScanRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|s| {
                        vec![
                            s.id,
                            s.scan_type,
                            s.status,
                            s.started_at,
                            s.completed_at.unwrap_or_else(|| "N/A".to_string()),
                            s.findings_count.to_string(),
                            s.critical.to_string(),
                            s.high.to_string(),
                            s.medium.to_string(),
                            s.low.to_string(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "policies" => {
                let data = self.backend.query_policies(None).await?;
                let cols = PolicyRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|p| {
                        vec![
                            p.id,
                            p.name,
                            p.policy_type,
                            p.status,
                            p.rules_count.to_string(),
                            p.violations.to_string(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "findings" => {
                let data = self.backend.query_findings(None).await?;
                let cols = FindingRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|f| {
                        vec![
                            f.id,
                            f.scan_id,
                            f.rule_id,
                            f.severity,
                            f.file,
                            f.line.map(|l| l.to_string()).unwrap_or_else(|| "N/A".to_string()),
                            f.message,
                            f.status,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "advisories" => {
                let data = self.backend.query_advisories(None).await?;
                let cols = AdvisoryRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|a| {
                        vec![
                            a.id,
                            a.title,
                            a.severity,
                            a.affected_packages.join(", "),
                            a.published_at,
                            a.patched_versions.join(", "),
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

impl Vql<MockSecurityBackend> {
    /// Create a new VQL instance with the mock backend for testing
    pub fn mock() -> Self {
        Self::new(MockSecurityBackend::new())
    }
}

#[async_trait]
impl<B: SecurityBackend> QueryEngine for Vql<B> {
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
        None // Security is system-wide, not path-based
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_vql() -> Vql<MockSecurityBackend> {
        Vql::new(MockSecurityBackend::new())
    }

    #[test]
    fn test_parse_select_vulnerabilities() {
        let vql = create_vql();
        let result = vql.parse("SELECT * FROM vulnerabilities");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_cves() {
        let vql = create_vql();
        let result = vql.parse("SELECT * FROM cves");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_scans() {
        let vql = create_vql();
        let result = vql.parse("SELECT * FROM scans");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_policies() {
        let vql = create_vql();
        let result = vql.parse("SELECT * FROM policies");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_findings() {
        let vql = create_vql();
        let result = vql.parse("SELECT * FROM findings");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_advisories() {
        let vql = create_vql();
        let result = vql.parse("SELECT * FROM advisories");
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_execute_select_vulnerabilities() {
        let vql = create_vql();
        let result = vql.execute("SELECT * FROM vulnerabilities").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 8);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_cves() {
        let vql = create_vql();
        let result = vql.execute("SELECT * FROM cves").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 6);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_scans() {
        let vql = create_vql();
        let result = vql.execute("SELECT * FROM scans").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 10);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_policies() {
        let vql = create_vql();
        let result = vql.execute("SELECT * FROM policies").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 6);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_findings() {
        let vql = create_vql();
        let result = vql.execute("SELECT * FROM findings").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 8);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_advisories() {
        let vql = create_vql();
        let result = vql.execute("SELECT * FROM advisories").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 6);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_validate_query() {
        let vql = create_vql();
        assert!(vql.validate("SELECT * FROM vulnerabilities").is_ok());
        assert!(vql.validate("SELECT * FROM cves").is_ok());
        assert!(vql.validate("INVALID QUERY").is_err());
    }

    #[tokio::test]
    async fn test_unknown_table() {
        let vql = create_vql();
        let result = vql.execute("SELECT * FROM unknown_table").await;
        assert!(result.is_err());
    }

    #[test]
    fn test_mock_constructor() {
        let vql = Vql::mock();
        assert!(vql.validate("SELECT * FROM vulnerabilities").is_ok());
    }

    #[tokio::test]
    async fn test_select_with_limit() {
        let vql = create_vql();
        let result = vql.execute("SELECT * FROM vulnerabilities LIMIT 2").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.rows.len(), 2);
    }

    #[tokio::test]
    async fn test_mock_data_variety() {
        let vql = create_vql();

        // Test vulnerabilities have different severities
        let result = vql.execute("SELECT * FROM vulnerabilities").await.unwrap();
        let severities: Vec<String> = result.rows.iter().map(|r| r[2].clone()).collect();
        assert!(severities.contains(&"critical".to_string()));
        assert!(severities.contains(&"high".to_string()));
        assert!(severities.contains(&"medium".to_string()));

        // Test vulnerabilities have different statuses
        let statuses: Vec<String> = result.rows.iter().map(|r| r[3].clone()).collect();
        assert!(statuses.contains(&"open".to_string()));
        assert!(statuses.contains(&"suppressed".to_string()));

        // Test scans have different types
        let result = vql.execute("SELECT * FROM scans").await.unwrap();
        let scan_types: Vec<String> = result.rows.iter().map(|r| r[1].clone()).collect();
        assert!(scan_types.contains(&"container".to_string()));
        assert!(scan_types.contains(&"code".to_string()));
        assert!(scan_types.contains(&"dependency".to_string()));

        // Test CVEs have different severities
        let result = vql.execute("SELECT * FROM cves").await.unwrap();
        let severities: Vec<String> = result.rows.iter().map(|r| r[2].clone()).collect();
        assert!(severities.contains(&"critical".to_string()));
        assert!(severities.contains(&"high".to_string()));
        assert!(severities.contains(&"medium".to_string()));
    }

    #[tokio::test]
    async fn test_mock_backend_scan() {
        let backend = MockSecurityBackend::new();
        let result = backend.scan("myapp:latest", "container").await;
        assert!(result.is_ok());
        let scan_id = result.unwrap();
        assert!(scan_id.starts_with("scan-"));
    }

    #[tokio::test]
    async fn test_mock_backend_scan_validation() {
        let backend = MockSecurityBackend::new();

        // Empty target should fail
        let result = backend.scan("", "container").await;
        assert!(result.is_err());

        // Empty scan type should fail
        let result = backend.scan("myapp:latest", "").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_backend_suppress_vulnerability() {
        let backend = MockSecurityBackend::new();
        let result = backend.suppress_vulnerability("vuln-001", "False positive").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_mock_backend_suppress_vulnerability_validation() {
        let backend = MockSecurityBackend::new();

        // Empty vuln_id should fail
        let result = backend.suppress_vulnerability("", "reason").await;
        assert!(result.is_err());

        // Empty reason should fail
        let result = backend.suppress_vulnerability("vuln-001", "").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_backend_remediate() {
        let backend = MockSecurityBackend::new();
        let result = backend.remediate("vuln-001", "upgrade").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_mock_backend_create_exception() {
        let backend = MockSecurityBackend::new();
        let result = backend.create_exception("vuln-001", "30d", "Accepted risk").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_mock_backend_create_exception_validation() {
        let backend = MockSecurityBackend::new();

        // Empty vuln_id should fail
        let result = backend.create_exception("", "30d", "reason").await;
        assert!(result.is_err());

        // Empty expiry should fail
        let result = backend.create_exception("vuln-001", "", "reason").await;
        assert!(result.is_err());

        // Empty justification should fail
        let result = backend.create_exception("vuln-001", "30d", "").await;
        assert!(result.is_err());
    }
}
