//! SQS - Secrets Query Language
//!
//! SQL-like queries for secrets management including vaults, secrets, rotations, and access control.
//!
//! # Example
//!
//! ```rust,ignore
//! use sqs::{Sqs, QueryEngine, MockSecretsBackend};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let backend = MockSecretsBackend::new();
//!     let sqs = Sqs::new(backend);
//!
//!     // Query secrets
//!     let result = sqs.execute("SELECT * FROM secrets WHERE vault = 'production'").await?;
//!     println!("{:?}", result);
//!
//!     // Rotate a secret
//!     sqs.execute("ROTATE SECRET 'secret-1'").await?;
//!
//!     // Query access logs
//!     let result = sqs.execute("SELECT * FROM access_logs").await?;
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
fn write_result(message: String) -> QueryResult {
    QueryResult {
        columns: vec!["result".to_string()],
        rows: vec![vec![message]],
        stats: QueryStats::default(),
    }
}

/// SQS query engine for secrets management operations
pub struct Sqs<B: SecretsBackend> {
    backend: B,
}

impl<B: SecretsBackend> Sqs<B> {
    /// Create a new SQS instance with a custom backend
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
            RotateSecret(s) => {
                let rotation_id = self.backend.rotate_secret(&s.secret_id).await?;
                Ok(write_result(format!(
                    "Secret '{}' rotation initiated with ID '{}'",
                    s.secret_id, rotation_id
                )))
            }
            RevokeAccess(s) => {
                self.backend
                    .revoke_access(&s.secret_id, &s.principal)
                    .await?;
                Ok(write_result(format!(
                    "Revoked access for '{}' to secret '{}'",
                    s.principal, s.secret_id
                )))
            }
            GrantAccess(s) => {
                self.backend
                    .grant_access(&s.secret_id, &s.principal, &s.permissions)
                    .await?;
                Ok(write_result(format!(
                    "Granted '{}' access to '{}' for secret '{}'",
                    s.permissions, s.principal, s.secret_id
                )))
            }
            CreateSecret(s) => {
                let secret_id = self
                    .backend
                    .create_secret(&s.name, &s.vault, &s.value)
                    .await?;
                Ok(write_result(format!(
                    "Created secret '{}' in vault '{}' with ID '{}'",
                    s.name, s.vault, secret_id
                )))
            }
            // Non-secrets operations are not supported
            _ => Err(QlError::Other("Operation not supported by SQS".into())),
        }
    }

    async fn execute_select(&self, stmt: &ql_core::SelectStatement) -> Result<QueryResult> {
        let table = stmt.table.to_lowercase();

        let (columns, rows): (Vec<String>, Vec<Vec<String>>) = match table.as_str() {
            "secrets" => {
                let data = self.backend.query_secrets(None).await?;
                let cols = SecretRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|s| {
                        vec![
                            s.id,
                            s.name,
                            s.vault,
                            s.version.to_string(),
                            s.created_at,
                            s.expires_at.unwrap_or_else(|| "N/A".to_string()),
                            s.rotated_at.unwrap_or_else(|| "N/A".to_string()),
                            s.accessed_at.unwrap_or_else(|| "N/A".to_string()),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "vaults" => {
                let data = self.backend.query_vaults(None).await?;
                let cols = VaultRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|v| {
                        vec![
                            v.id,
                            v.name,
                            v.vault_type,
                            v.status,
                            v.secrets_count.to_string(),
                            v.created_at,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "rotations" => {
                let data = self.backend.query_rotations(None).await?;
                let cols = RotationRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|r| {
                        vec![
                            r.id,
                            r.secret_id,
                            r.status,
                            r.scheduled_at,
                            r.completed_at.unwrap_or_else(|| "N/A".to_string()),
                            r.next_rotation.unwrap_or_else(|| "N/A".to_string()),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "access_logs" => {
                let data = self.backend.query_access_logs(None).await?;
                let cols = AccessLogRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|a| {
                        vec![
                            a.id,
                            a.secret_id,
                            a.accessor,
                            a.action,
                            a.timestamp,
                            a.ip_address,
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
                            p.vault,
                            p.permissions,
                            p.principals,
                            p.created_at,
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

impl Sqs<MockSecretsBackend> {
    /// Create a new SQS instance with the mock backend for testing
    pub fn mock() -> Self {
        Self::new(MockSecretsBackend::new())
    }
}

#[async_trait]
impl<B: SecretsBackend> QueryEngine for Sqs<B> {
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
        None // Secrets management is service-based, not path-based
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_sqs() -> Sqs<MockSecretsBackend> {
        Sqs::new(MockSecretsBackend::new())
    }

    #[test]
    fn test_mock_constructor() {
        let sqs = Sqs::mock();
        assert!(sqs.validate("SELECT * FROM secrets").is_ok());
    }

    #[test]
    fn test_parse_select_secrets() {
        let sqs = create_sqs();
        let result = sqs.parse("SELECT * FROM secrets");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_vaults() {
        let sqs = create_sqs();
        let result = sqs.parse("SELECT * FROM vaults");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_rotations() {
        let sqs = create_sqs();
        let result = sqs.parse("SELECT * FROM rotations");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_access_logs() {
        let sqs = create_sqs();
        let result = sqs.parse("SELECT * FROM access_logs");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_policies() {
        let sqs = create_sqs();
        let result = sqs.parse("SELECT * FROM policies");
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_execute_select_secrets() {
        let sqs = create_sqs();
        let result = sqs.execute("SELECT * FROM secrets").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 8);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_vaults() {
        let sqs = create_sqs();
        let result = sqs.execute("SELECT * FROM vaults").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 6);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_rotations() {
        let sqs = create_sqs();
        let result = sqs.execute("SELECT * FROM rotations").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 6);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_access_logs() {
        let sqs = create_sqs();
        let result = sqs.execute("SELECT * FROM access_logs").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 6);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_policies() {
        let sqs = create_sqs();
        let result = sqs.execute("SELECT * FROM policies").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 6);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_select_with_limit() {
        let sqs = create_sqs();
        let result = sqs.execute("SELECT * FROM secrets LIMIT 2").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.rows.len(), 2);
    }

    #[tokio::test]
    async fn test_validate_query() {
        let sqs = create_sqs();
        assert!(sqs.validate("SELECT * FROM secrets").is_ok());
        assert!(sqs.validate("SELECT * FROM vaults").is_ok());
        assert!(sqs.validate("INVALID QUERY").is_err());
    }

    #[tokio::test]
    async fn test_unknown_table() {
        let sqs = create_sqs();
        let result = sqs.execute("SELECT * FROM unknown_table").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_data_variety() {
        let sqs = create_sqs();

        // Test secrets have different vaults
        let result = sqs.execute("SELECT * FROM secrets").await.unwrap();
        let vaults: Vec<String> = result.rows.iter().map(|r| r[2].clone()).collect();
        assert!(vaults.contains(&"production".to_string()));
        assert!(vaults.contains(&"staging".to_string()));

        // Test vaults have different types
        let result = sqs.execute("SELECT * FROM vaults").await.unwrap();
        let types: Vec<String> = result.rows.iter().map(|r| r[2].clone()).collect();
        assert!(types.contains(&"kv-v2".to_string()));
        assert!(types.contains(&"kv-v1".to_string()));

        // Test rotations have different statuses
        let result = sqs.execute("SELECT * FROM rotations").await.unwrap();
        let statuses: Vec<String> = result.rows.iter().map(|r| r[2].clone()).collect();
        assert!(statuses.contains(&"completed".to_string()));
        assert!(statuses.contains(&"pending".to_string()));
        assert!(statuses.contains(&"failed".to_string()));
    }

    #[tokio::test]
    async fn test_mock_backend_rotate_secret() {
        let backend = MockSecretsBackend::new();
        let result = backend.rotate_secret("secret-1").await;
        assert!(result.is_ok());
        assert!(result.unwrap().starts_with("rotation-"));
    }

    #[tokio::test]
    async fn test_mock_backend_rotate_secret_validation() {
        let backend = MockSecretsBackend::new();
        let result = backend.rotate_secret("").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_backend_revoke_access() {
        let backend = MockSecretsBackend::new();
        let result = backend.revoke_access("secret-1", "user:test").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_mock_backend_revoke_access_validation() {
        let backend = MockSecretsBackend::new();
        let result = backend.revoke_access("", "user:test").await;
        assert!(result.is_err());

        let result = backend.revoke_access("secret-1", "").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_backend_grant_access() {
        let backend = MockSecretsBackend::new();
        let result = backend.grant_access("secret-1", "user:test", "read").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_mock_backend_grant_access_validation() {
        let backend = MockSecretsBackend::new();
        let result = backend.grant_access("", "user:test", "read").await;
        assert!(result.is_err());

        let result = backend.grant_access("secret-1", "", "read").await;
        assert!(result.is_err());

        let result = backend.grant_access("secret-1", "user:test", "").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_backend_create_secret() {
        let backend = MockSecretsBackend::new();
        let result = backend.create_secret("my-secret", "production", "secret-value").await;
        assert!(result.is_ok());
        assert!(result.unwrap().starts_with("secret-"));
    }

    #[tokio::test]
    async fn test_mock_backend_create_secret_validation() {
        let backend = MockSecretsBackend::new();
        let result = backend.create_secret("", "production", "secret-value").await;
        assert!(result.is_err());

        let result = backend.create_secret("my-secret", "", "secret-value").await;
        assert!(result.is_err());
    }
}
