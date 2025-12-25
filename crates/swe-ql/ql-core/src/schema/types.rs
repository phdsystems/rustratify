//! Schema type definitions for SWE-QL domain schemas

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Complete domain schema definition
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct DomainSchema {
    /// Domain name (e.g., "kubernetes", "observability")
    pub domain: String,
    /// Short prefix for dot notation (e.g., "kql", "oql")
    pub prefix: String,
    /// Additional aliases (e.g., ["k8s"] for kubernetes)
    #[serde(default)]
    pub aliases: Vec<String>,
    /// Tables defined in this domain
    #[serde(default)]
    pub tables: HashMap<String, TableSchema>,
    /// Operations (write commands) defined in this domain
    #[serde(default)]
    pub operations: HashMap<String, OperationSchema>,
    /// Keywords specific to this domain
    #[serde(default)]
    pub keywords: Vec<String>,
}

/// Table schema definition
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct TableSchema {
    /// Column definitions
    pub columns: Vec<ColumnSchema>,
    /// Table aliases (e.g., "svc" for "services")
    #[serde(default)]
    pub aliases: Vec<String>,
}

/// Column definition within a table
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct ColumnSchema {
    /// Column name
    pub name: String,
    /// Column type (string, integer, float, boolean, json, array)
    #[serde(rename = "type")]
    pub col_type: String,
    /// Whether the column can be null
    #[serde(default)]
    pub nullable: bool,
}

/// Operation (write command) schema
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct OperationSchema {
    /// Primary keyword that starts this operation (e.g., "SCALE")
    pub keyword: String,
    /// Human-readable syntax description
    pub syntax: String,
    /// Statement enum variant name
    pub statement: String,
    /// Parameters for this operation
    #[serde(default)]
    pub parameters: Vec<ParameterSchema>,
}

/// Operation parameter definition
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct ParameterSchema {
    /// Parameter name
    pub name: String,
    /// Parameter type (identifier, number, string, flag)
    #[serde(rename = "type")]
    pub param_type: String,
    /// Whether the parameter is required
    #[serde(default)]
    pub required: bool,
    /// Keyword that introduces this parameter (e.g., "CONTAINER")
    #[serde(default)]
    pub keyword: Option<String>,
    /// Multi-word clause that introduces this parameter (e.g., "IN NAMESPACE")
    #[serde(default)]
    pub clause: Option<String>,
}

/// Core SQL schema (shared across all domains)
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct CoreSchema {
    /// Core SQL keywords
    #[serde(default)]
    pub keywords: Vec<String>,
    /// Operators
    #[serde(default)]
    pub operators: Vec<String>,
    /// Aggregate functions
    #[serde(default)]
    pub functions: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_domain_schema_deserialize() {
        let yaml = r#"
domain: kubernetes
prefix: kql
aliases:
  - k8s
tables:
  pods:
    columns:
      - { name: name, type: string }
      - { name: namespace, type: string }
      - { name: status, type: string }
keywords:
  - SCALE
  - LOGS
"#;
        let schema: DomainSchema = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(schema.domain, "kubernetes");
        assert_eq!(schema.prefix, "kql");
        assert_eq!(schema.aliases, vec!["k8s"]);
        assert!(schema.tables.contains_key("pods"));
        assert_eq!(schema.tables["pods"].columns.len(), 3);
        assert_eq!(schema.keywords, vec!["SCALE", "LOGS"]);
    }

    #[test]
    fn test_operation_schema_deserialize() {
        let yaml = r#"
keyword: SCALE
syntax: "SCALE DEPLOYMENT <name> TO <replicas>"
statement: ScaleDeploymentStatement
parameters:
  - { name: name, type: identifier, required: true }
  - { name: replicas, type: number, required: true }
  - { name: namespace, type: identifier, required: false, clause: "IN NAMESPACE" }
"#;
        let op: OperationSchema = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(op.keyword, "SCALE");
        assert_eq!(op.statement, "ScaleDeploymentStatement");
        assert_eq!(op.parameters.len(), 3);
        assert!(op.parameters[0].required);
        assert_eq!(op.parameters[2].clause, Some("IN NAMESPACE".to_string()));
    }

    #[test]
    fn test_column_nullable() {
        let yaml = r#"
name: trace_id
type: string
nullable: true
"#;
        let col: ColumnSchema = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(col.name, "trace_id");
        assert!(col.nullable);
    }
}
