//! AQL - Artifacts Query Language
//!
//! SQL-like queries for artifact management including packages, images, releases, and dependencies.
//!
//! # Example
//!
//! ```rust,ignore
//! use aql::{Aql, QueryEngine, MockArtifactsBackend};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let backend = MockArtifactsBackend::new();
//!     let aql = Aql::new(backend);
//!
//!     // Query packages
//!     let result = aql.execute("SELECT * FROM packages WHERE registry = 'crates.io'").await?;
//!     println!("{:?}", result);
//!
//!     // Query container images
//!     let result = aql.execute("SELECT * FROM images WHERE tag = 'latest'").await?;
//!     println!("{:?}", result);
//!
//!     // Publish a package
//!     aql.execute("PUBLISH PACKAGE 'my-package' VERSION '1.0.0' TO REGISTRY 'npm'").await?;
//!
//!     Ok(())
//! }
//! ```

mod backend;
mod rows;

pub use backend::{
    ArtifactsBackend, MockArtifactsBackend, PackageFilters, ImageFilters, ReleaseFilters,
    DependencyFilters, RegistryFilters, PackageData, ImageData, ReleaseData,
    DependencyData, RegistryData,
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

/// AQL query engine for artifact operations
pub struct Aql<B: ArtifactsBackend> {
    backend: B,
}

impl<B: ArtifactsBackend> Aql<B> {
    /// Create a new AQL instance with a custom backend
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
            PublishPackage(s) => {
                self.backend
                    .publish_package(&s.package_name, &s.version, &s.registry)
                    .await?;
                Ok(write_result(format!(
                    "Published package {} version {} to {}",
                    s.package_name, s.version, s.registry
                )))
            }
            DeprecatePackage(s) => {
                self.backend
                    .deprecate_package(&s.package_name, &s.version)
                    .await?;
                Ok(write_result(format!(
                    "Deprecated package {} version {}",
                    s.package_name, s.version
                )))
            }
            PromoteImage(s) => {
                self.backend.promote_image(&s.image_id, &s.new_tag).await?;
                Ok(write_result(format!(
                    "Promoted image {} to tag {}",
                    s.image_id, s.new_tag
                )))
            }
            DeleteVersion(s) => {
                self.backend
                    .delete_version(&s.artifact_id, &s.version)
                    .await?;
                Ok(write_result(format!(
                    "Deleted version {} of artifact {}",
                    s.version, s.artifact_id
                )))
            }
            // Non-artifacts operations are not supported
            _ => Err(QlError::Other("Operation not supported by AQL".into())),
        }
    }

    async fn execute_select(&self, stmt: &ql_core::SelectStatement) -> Result<QueryResult> {
        let table = stmt.table.to_lowercase();

        let (columns, rows): (Vec<String>, Vec<Vec<String>>) = match table.as_str() {
            "packages" => {
                let data = self.backend.query_packages(None).await?;
                let cols = PackageRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|p| {
                        vec![
                            p.id,
                            p.name,
                            p.version,
                            p.registry,
                            p.downloads.to_string(),
                            p.size.to_string(),
                            p.published_at,
                            p.author,
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "images" => {
                let data = self.backend.query_images(None).await?;
                let cols = ImageRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|i| {
                        vec![
                            i.id,
                            i.repository,
                            i.tag,
                            i.digest,
                            i.size.to_string(),
                            i.created_at,
                            i.pulled_at.unwrap_or_else(|| "N/A".to_string()),
                            i.layers.to_string(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "releases" => {
                let data = self.backend.query_releases(None).await?;
                let cols = ReleaseRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|r| {
                        vec![
                            r.id,
                            r.version,
                            r.status,
                            r.created_at,
                            r.published_at.unwrap_or_else(|| "N/A".to_string()),
                            r.assets_count.to_string(),
                            r.downloads.to_string(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "dependencies" => {
                let data = self.backend.query_dependencies(None).await?;
                let cols = DependencyRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|d| {
                        vec![
                            d.id,
                            d.package,
                            d.version,
                            d.dep_type,
                            d.direct.to_string(),
                            d.vulnerabilities.to_string(),
                        ]
                    })
                    .collect();
                (cols.into_iter().map(String::from).collect(), rows)
            }
            "registries" => {
                let data = self.backend.query_registries(None).await?;
                let cols = RegistryRow::columns();
                let rows: Vec<Vec<String>> = data
                    .into_iter()
                    .map(|r| {
                        vec![
                            r.id,
                            r.name,
                            r.reg_type,
                            r.url,
                            r.packages_count.to_string(),
                            r.status,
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

impl Aql<MockArtifactsBackend> {
    /// Create a new AQL instance with the mock backend for testing
    pub fn mock() -> Self {
        Self::new(MockArtifactsBackend::new())
    }
}

#[async_trait]
impl<B: ArtifactsBackend> QueryEngine for Aql<B> {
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
        None // Artifacts are registry-based, not path-based
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_aql() -> Aql<MockArtifactsBackend> {
        Aql::mock()
    }

    #[test]
    fn test_mock_constructor() {
        let aql = Aql::mock();
        assert!(aql.validate("SELECT * FROM packages").is_ok());
    }

    #[test]
    fn test_parse_select_packages() {
        let aql = create_aql();
        let result = aql.parse("SELECT * FROM packages");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_images() {
        let aql = create_aql();
        let result = aql.parse("SELECT * FROM images");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_releases() {
        let aql = create_aql();
        let result = aql.parse("SELECT * FROM releases");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_dependencies() {
        let aql = create_aql();
        let result = aql.parse("SELECT * FROM dependencies");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_select_registries() {
        let aql = create_aql();
        let result = aql.parse("SELECT * FROM registries");
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_execute_select_packages() {
        let aql = create_aql();
        let result = aql.execute("SELECT * FROM packages").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 8);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_images() {
        let aql = create_aql();
        let result = aql.execute("SELECT * FROM images").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 8);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_releases() {
        let aql = create_aql();
        let result = aql.execute("SELECT * FROM releases").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 7);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_execute_select_dependencies() {
        let aql = create_aql();
        let result = aql.execute("SELECT * FROM dependencies").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 6);
        assert_eq!(result.rows.len(), 4);
    }

    #[tokio::test]
    async fn test_execute_select_registries() {
        let aql = create_aql();
        let result = aql.execute("SELECT * FROM registries").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.columns.len(), 6);
        assert_eq!(result.rows.len(), 3);
    }

    #[tokio::test]
    async fn test_select_with_limit() {
        let aql = create_aql();
        let result = aql.execute("SELECT * FROM packages LIMIT 2").await;
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.rows.len(), 2);
    }

    #[tokio::test]
    async fn test_validate_query() {
        let aql = create_aql();
        assert!(aql.validate("SELECT * FROM packages").is_ok());
        assert!(aql.validate("SELECT * FROM images").is_ok());
        assert!(aql.validate("INVALID QUERY").is_err());
    }

    #[tokio::test]
    async fn test_unknown_table() {
        let aql = create_aql();
        let result = aql.execute("SELECT * FROM unknown_table").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_backend_publish_package() {
        let backend = MockArtifactsBackend::new();
        let result = backend.publish_package("test-pkg", "1.0.0", "npm").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_mock_backend_publish_package_validation() {
        let backend = MockArtifactsBackend::new();
        let result = backend.publish_package("", "1.0.0", "npm").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_backend_deprecate_package() {
        let backend = MockArtifactsBackend::new();
        let result = backend.deprecate_package("test-pkg", "1.0.0").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_mock_backend_promote_image() {
        let backend = MockArtifactsBackend::new();
        let result = backend.promote_image("img-123", "v1.0.0").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_mock_backend_delete_version() {
        let backend = MockArtifactsBackend::new();
        let result = backend.delete_version("pkg-123", "1.0.0").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_mock_data_variety() {
        let aql = create_aql();

        // Test packages from different registries
        let result = aql.execute("SELECT * FROM packages").await.unwrap();
        let registries: Vec<String> = result.rows.iter().map(|r| r[3].clone()).collect();
        assert!(registries.contains(&"crates.io".to_string()));
        assert!(registries.contains(&"npm".to_string()));

        // Test images with different tags
        let result = aql.execute("SELECT * FROM images").await.unwrap();
        let tags: Vec<String> = result.rows.iter().map(|r| r[2].clone()).collect();
        assert!(tags.contains(&"latest".to_string()));
        assert!(tags.contains(&"16-alpine".to_string()));

        // Test releases with different statuses
        let result = aql.execute("SELECT * FROM releases").await.unwrap();
        let statuses: Vec<String> = result.rows.iter().map(|r| r[2].clone()).collect();
        assert!(statuses.contains(&"published".to_string()));
        assert!(statuses.contains(&"draft".to_string()));
        assert!(statuses.contains(&"deprecated".to_string()));

        // Test dependencies with direct and transitive
        let result = aql.execute("SELECT * FROM dependencies").await.unwrap();
        let direct_values: Vec<String> = result.rows.iter().map(|r| r[4].clone()).collect();
        assert!(direct_values.contains(&"true".to_string()));
        assert!(direct_values.contains(&"false".to_string()));
    }
}
