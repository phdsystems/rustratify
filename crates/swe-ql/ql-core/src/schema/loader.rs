//! Schema loading and registry for SWE-QL

use super::types::{DomainSchema, TableSchema};
use std::collections::HashMap;

/// Registry for all loaded domain schemas
#[derive(Debug, Default)]
pub struct SchemaRegistry {
    /// Domain schemas indexed by domain name
    domains: HashMap<String, DomainSchema>,
    /// Prefix to domain name mapping (e.g., "kql" -> "kubernetes")
    prefix_map: HashMap<String, String>,
    /// Alias to domain name mapping (e.g., "k8s" -> "kubernetes")
    alias_map: HashMap<String, String>,
    /// Table name to domain mapping for bare table resolution
    table_to_domain: HashMap<String, String>,
}

/// Result of resolving a qualified table reference
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedTable<'a> {
    /// The domain this table belongs to
    pub domain: &'a DomainSchema,
    /// The table schema
    pub table: &'a TableSchema,
    /// The canonical table name
    pub table_name: String,
}

impl SchemaRegistry {
    /// Create a new empty schema registry
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a domain schema
    pub fn register(&mut self, schema: DomainSchema) {
        let domain_name = schema.domain.clone();

        // Map prefix to domain
        self.prefix_map
            .insert(schema.prefix.clone(), domain_name.clone());

        // Map aliases to domain
        for alias in &schema.aliases {
            self.alias_map.insert(alias.clone(), domain_name.clone());
        }

        // Map table names (and aliases) to domain for bare table resolution
        for (table_name, table_schema) in &schema.tables {
            self.table_to_domain
                .insert(table_name.clone(), domain_name.clone());
            for alias in &table_schema.aliases {
                self.table_to_domain
                    .insert(alias.clone(), domain_name.clone());
            }
        }

        // Store the schema
        self.domains.insert(domain_name, schema);
    }

    /// Get a domain schema by name
    pub fn get_domain(&self, name: &str) -> Option<&DomainSchema> {
        self.domains.get(name)
    }

    /// Get all registered domains
    pub fn domains(&self) -> impl Iterator<Item = &DomainSchema> {
        self.domains.values()
    }

    /// Resolve a domain reference (by name, prefix, or alias)
    pub fn resolve_domain(&self, reference: &str) -> Option<&DomainSchema> {
        let lower = reference.to_lowercase();

        // Try direct domain name first
        if let Some(schema) = self.domains.get(&lower) {
            return Some(schema);
        }

        // Try prefix
        if let Some(domain_name) = self.prefix_map.get(&lower) {
            return self.domains.get(domain_name);
        }

        // Try alias
        if let Some(domain_name) = self.alias_map.get(&lower) {
            return self.domains.get(domain_name);
        }

        None
    }

    /// Resolve a table reference
    ///
    /// Supports multiple formats:
    /// - "pods" - bare table name (resolved to first matching domain)
    /// - "kql.pods" - prefix-qualified
    /// - "kubernetes.pods" - domain-qualified
    /// - "k8s.pods" - alias-qualified
    pub fn resolve_table(&self, qualified: &str) -> Option<ResolvedTable<'_>> {
        let lower = qualified.to_lowercase();

        if let Some((schema_ref, table_ref)) = lower.split_once('.') {
            // Qualified table reference
            let domain = self.resolve_domain(schema_ref)?;
            let (table_name, table) = self.find_table_in_domain(domain, table_ref)?;
            Some(ResolvedTable {
                domain,
                table,
                table_name,
            })
        } else {
            // Bare table name - look up in table_to_domain mapping
            let domain_name = self.table_to_domain.get(&lower)?;
            let domain = self.domains.get(domain_name)?;
            let (table_name, table) = self.find_table_in_domain(domain, &lower)?;
            Some(ResolvedTable {
                domain,
                table,
                table_name,
            })
        }
    }

    /// Find a table in a domain by name or alias
    fn find_table_in_domain<'a>(
        &self,
        domain: &'a DomainSchema,
        table_ref: &str,
    ) -> Option<(String, &'a TableSchema)> {
        // Try direct table name
        if let Some(table) = domain.tables.get(table_ref) {
            return Some((table_ref.to_string(), table));
        }

        // Try table aliases
        for (name, table) in &domain.tables {
            if table.aliases.iter().any(|a| a.to_lowercase() == table_ref) {
                return Some((name.clone(), table));
            }
        }

        None
    }

    /// Load schemas from a directory
    #[allow(dead_code)]
    pub fn load_from_directory(&mut self, path: &std::path::Path) -> Result<(), std::io::Error> {
        use std::fs;

        // Load core schema if it exists
        let core_path = path.join("core.yaml");
        if core_path.exists() {
            // Core schema is handled separately
        }

        // Load domain schemas
        let domains_path = path.join("domains");
        if domains_path.exists() {
            for entry in fs::read_dir(domains_path)? {
                let entry = entry?;
                let file_path = entry.path();
                if file_path.extension().map_or(false, |e| e == "yaml" || e == "yml") {
                    let content = fs::read_to_string(&file_path)?;
                    if let Ok(schema) = serde_yaml::from_str::<DomainSchema>(&content) {
                        self.register(schema);
                    }
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::types::{ColumnSchema, TableSchema};

    fn create_test_registry() -> SchemaRegistry {
        let mut registry = SchemaRegistry::new();

        // Create kubernetes schema
        let mut k8s_tables = HashMap::new();
        k8s_tables.insert(
            "pods".to_string(),
            TableSchema {
                columns: vec![
                    ColumnSchema {
                        name: "name".to_string(),
                        col_type: "string".to_string(),
                        nullable: false,
                    },
                    ColumnSchema {
                        name: "namespace".to_string(),
                        col_type: "string".to_string(),
                        nullable: false,
                    },
                ],
                aliases: vec!["po".to_string()],
            },
        );
        k8s_tables.insert(
            "deployments".to_string(),
            TableSchema {
                columns: vec![ColumnSchema {
                    name: "name".to_string(),
                    col_type: "string".to_string(),
                    nullable: false,
                }],
                aliases: vec!["deploy".to_string()],
            },
        );

        let k8s_schema = DomainSchema {
            domain: "kubernetes".to_string(),
            prefix: "kql".to_string(),
            aliases: vec!["k8s".to_string()],
            tables: k8s_tables,
            operations: HashMap::new(),
            keywords: vec!["SCALE".to_string(), "LOGS".to_string()],
        };

        registry.register(k8s_schema);
        registry
    }

    #[test]
    fn test_resolve_domain_by_name() {
        let registry = create_test_registry();
        let domain = registry.resolve_domain("kubernetes").unwrap();
        assert_eq!(domain.domain, "kubernetes");
    }

    #[test]
    fn test_resolve_domain_by_prefix() {
        let registry = create_test_registry();
        let domain = registry.resolve_domain("kql").unwrap();
        assert_eq!(domain.domain, "kubernetes");
    }

    #[test]
    fn test_resolve_domain_by_alias() {
        let registry = create_test_registry();
        let domain = registry.resolve_domain("k8s").unwrap();
        assert_eq!(domain.domain, "kubernetes");
    }

    #[test]
    fn test_resolve_bare_table() {
        let registry = create_test_registry();
        let resolved = registry.resolve_table("pods").unwrap();
        assert_eq!(resolved.domain.domain, "kubernetes");
        assert_eq!(resolved.table_name, "pods");
    }

    #[test]
    fn test_resolve_qualified_table_prefix() {
        let registry = create_test_registry();
        let resolved = registry.resolve_table("kql.pods").unwrap();
        assert_eq!(resolved.domain.domain, "kubernetes");
        assert_eq!(resolved.table_name, "pods");
    }

    #[test]
    fn test_resolve_qualified_table_domain() {
        let registry = create_test_registry();
        let resolved = registry.resolve_table("kubernetes.pods").unwrap();
        assert_eq!(resolved.domain.domain, "kubernetes");
        assert_eq!(resolved.table_name, "pods");
    }

    #[test]
    fn test_resolve_qualified_table_alias() {
        let registry = create_test_registry();
        let resolved = registry.resolve_table("k8s.pods").unwrap();
        assert_eq!(resolved.domain.domain, "kubernetes");
        assert_eq!(resolved.table_name, "pods");
    }

    #[test]
    fn test_resolve_table_by_table_alias() {
        let registry = create_test_registry();
        let resolved = registry.resolve_table("kql.po").unwrap();
        assert_eq!(resolved.domain.domain, "kubernetes");
        assert_eq!(resolved.table_name, "pods");
    }

    #[test]
    fn test_resolve_unknown_table() {
        let registry = create_test_registry();
        assert!(registry.resolve_table("unknown").is_none());
    }

    #[test]
    fn test_resolve_unknown_domain() {
        let registry = create_test_registry();
        assert!(registry.resolve_table("unknown.pods").is_none());
    }
}
