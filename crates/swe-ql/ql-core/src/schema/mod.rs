//! Schema system for SWE-QL
//!
//! This module provides a declarative YAML-based schema system that defines:
//! - Domain schemas (tables, operations, keywords)
//! - Table schemas (columns with types)
//! - Operation schemas (parameters, syntax)
//!
//! # Example
//!
//! ```rust,ignore
//! use ql_core::schema::{SchemaRegistry, DomainSchema};
//!
//! let mut registry = SchemaRegistry::new();
//!
//! // Load a domain schema
//! let schema: DomainSchema = serde_yaml::from_str(yaml_content)?;
//! registry.register(schema);
//!
//! // Resolve a table reference
//! if let Some(resolved) = registry.resolve_table("kql.pods") {
//!     println!("Domain: {}", resolved.domain.domain);
//!     println!("Table: {}", resolved.table_name);
//! }
//! ```

mod loader;
mod types;

pub use loader::{ResolvedTable, SchemaRegistry};
pub use types::{
    ColumnSchema, CoreSchema, DomainSchema, OperationSchema, ParameterSchema, TableSchema,
};
