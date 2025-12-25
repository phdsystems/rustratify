//! Symbol search provider interface

use async_trait::async_trait;
use fql_common::{FqlError, Result};
use std::path::PathBuf;

/// Represents a symbol's location in the codebase
#[derive(Debug, Clone)]
pub struct SymbolLocation {
    /// Path to the file containing the symbol
    pub path: PathBuf,
    /// Line number where the symbol is located (1-indexed)
    pub line: usize,
    /// Column number where the symbol starts (1-indexed)
    pub column: usize,
    /// The symbol name
    pub name: String,
    /// The symbol kind (function, class, variable, etc.)
    pub kind: SymbolKind,
    /// The full text of the line containing the symbol
    pub line_text: String,
    /// Optional containing scope (e.g., class or module name)
    pub scope: Option<String>,
}

/// Types of symbols that can be found
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SymbolKind {
    Function,
    Method,
    Class,
    Struct,
    Enum,
    Interface,
    Trait,
    Variable,
    Constant,
    Field,
    Module,
    Namespace,
    Other(String),
}

/// Provider trait for searching code symbols
#[async_trait]
pub trait SymbolSearcher: Send + Sync {
    /// Find symbol definitions (where symbols are declared/defined)
    ///
    /// # Arguments
    /// * `name` - The symbol name to search for
    /// * `paths` - Files to search in
    ///
    /// # Returns
    /// Vector of locations where the symbol is defined
    async fn find_definitions(
        &self,
        name: &str,
        paths: &[PathBuf],
    ) -> Result<Vec<SymbolLocation>>;

    /// Find symbol references (where symbols are used)
    ///
    /// # Arguments
    /// * `name` - The symbol name to search for
    /// * `paths` - Files to search in
    ///
    /// # Returns
    /// Vector of locations where the symbol is referenced
    async fn find_references(
        &self,
        name: &str,
        paths: &[PathBuf],
    ) -> Result<Vec<SymbolLocation>>;

    /// Find all occurrences of a symbol (both definitions and references)
    ///
    /// # Arguments
    /// * `name` - The symbol name to search for
    /// * `paths` - Files to search in
    ///
    /// # Returns
    /// Vector of all locations where the symbol appears
    async fn find_symbols(&self, name: &str, paths: &[PathBuf]) -> Result<Vec<SymbolLocation>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_symbol_location_creation() {
        let loc = SymbolLocation {
            path: PathBuf::from("/src/lib.rs"),
            line: 42,
            column: 10,
            name: String::from("calculate"),
            kind: SymbolKind::Function,
            line_text: String::from("fn calculate(x: i32) -> i32 {"),
            scope: Some(String::from("math_utils")),
        };
        assert_eq!(loc.path, PathBuf::from("/src/lib.rs"));
        assert_eq!(loc.line, 42);
        assert_eq!(loc.column, 10);
        assert_eq!(loc.name, "calculate");
        assert_eq!(loc.kind, SymbolKind::Function);
        assert_eq!(loc.line_text, "fn calculate(x: i32) -> i32 {");
        assert_eq!(loc.scope, Some(String::from("math_utils")));
    }

    #[test]
    fn test_symbol_location_no_scope() {
        let loc = SymbolLocation {
            path: PathBuf::from("/src/main.rs"),
            line: 1,
            column: 1,
            name: String::from("main"),
            kind: SymbolKind::Function,
            line_text: String::from("fn main() {"),
            scope: None,
        };
        assert_eq!(loc.scope, None);
    }

    #[test]
    fn test_symbol_location_clone() {
        let loc1 = SymbolLocation {
            path: PathBuf::from("/src/types.rs"),
            line: 15,
            column: 5,
            name: String::from("MyStruct"),
            kind: SymbolKind::Struct,
            line_text: String::from("pub struct MyStruct {"),
            scope: Some(String::from("module")),
        };
        let loc2 = loc1.clone();
        assert_eq!(loc2.path, loc1.path);
        assert_eq!(loc2.line, loc1.line);
        assert_eq!(loc2.column, loc1.column);
        assert_eq!(loc2.name, loc1.name);
        assert_eq!(loc2.kind, loc1.kind);
        assert_eq!(loc2.line_text, loc1.line_text);
        assert_eq!(loc2.scope, loc1.scope);
    }

    #[test]
    fn test_symbol_kind_function() {
        let kind = SymbolKind::Function;
        assert_eq!(kind, SymbolKind::Function);
    }

    #[test]
    fn test_symbol_kind_method() {
        let kind = SymbolKind::Method;
        assert_eq!(kind, SymbolKind::Method);
    }

    #[test]
    fn test_symbol_kind_class() {
        let kind = SymbolKind::Class;
        assert_eq!(kind, SymbolKind::Class);
    }

    #[test]
    fn test_symbol_kind_struct() {
        let kind = SymbolKind::Struct;
        assert_eq!(kind, SymbolKind::Struct);
    }

    #[test]
    fn test_symbol_kind_enum() {
        let kind = SymbolKind::Enum;
        assert_eq!(kind, SymbolKind::Enum);
    }

    #[test]
    fn test_symbol_kind_interface() {
        let kind = SymbolKind::Interface;
        assert_eq!(kind, SymbolKind::Interface);
    }

    #[test]
    fn test_symbol_kind_trait() {
        let kind = SymbolKind::Trait;
        assert_eq!(kind, SymbolKind::Trait);
    }

    #[test]
    fn test_symbol_kind_variable() {
        let kind = SymbolKind::Variable;
        assert_eq!(kind, SymbolKind::Variable);
    }

    #[test]
    fn test_symbol_kind_constant() {
        let kind = SymbolKind::Constant;
        assert_eq!(kind, SymbolKind::Constant);
    }

    #[test]
    fn test_symbol_kind_field() {
        let kind = SymbolKind::Field;
        assert_eq!(kind, SymbolKind::Field);
    }

    #[test]
    fn test_symbol_kind_module() {
        let kind = SymbolKind::Module;
        assert_eq!(kind, SymbolKind::Module);
    }

    #[test]
    fn test_symbol_kind_namespace() {
        let kind = SymbolKind::Namespace;
        assert_eq!(kind, SymbolKind::Namespace);
    }

    #[test]
    fn test_symbol_kind_other() {
        let kind = SymbolKind::Other(String::from("Custom"));
        assert_eq!(kind, SymbolKind::Other(String::from("Custom")));
    }

    #[test]
    fn test_symbol_kind_other_empty() {
        let kind = SymbolKind::Other(String::from(""));
        assert_eq!(kind, SymbolKind::Other(String::from("")));
    }

    #[test]
    fn test_symbol_kind_partial_eq() {
        // Test equality
        assert_eq!(SymbolKind::Function, SymbolKind::Function);
        assert_eq!(SymbolKind::Class, SymbolKind::Class);
        assert_eq!(
            SymbolKind::Other(String::from("A")),
            SymbolKind::Other(String::from("A"))
        );

        // Test inequality
        assert_ne!(SymbolKind::Function, SymbolKind::Method);
        assert_ne!(SymbolKind::Struct, SymbolKind::Class);
        assert_ne!(
            SymbolKind::Other(String::from("A")),
            SymbolKind::Other(String::from("B"))
        );
        assert_ne!(SymbolKind::Function, SymbolKind::Other(String::from("Function")));
    }

    #[test]
    fn test_symbol_kind_clone() {
        let kind1 = SymbolKind::Other(String::from("Custom"));
        let kind2 = kind1.clone();
        assert_eq!(kind1, kind2);
    }

    #[test]
    fn test_symbol_location_all_kinds() {
        let kinds = vec![
            (SymbolKind::Function, "function"),
            (SymbolKind::Method, "method"),
            (SymbolKind::Class, "class"),
            (SymbolKind::Struct, "struct"),
            (SymbolKind::Enum, "enum"),
            (SymbolKind::Interface, "interface"),
            (SymbolKind::Trait, "trait"),
            (SymbolKind::Variable, "variable"),
            (SymbolKind::Constant, "constant"),
            (SymbolKind::Field, "field"),
            (SymbolKind::Module, "module"),
            (SymbolKind::Namespace, "namespace"),
            (SymbolKind::Other(String::from("custom")), "custom"),
        ];

        for (kind, name) in kinds {
            let loc = SymbolLocation {
                path: PathBuf::from("/test.rs"),
                line: 1,
                column: 1,
                name: String::from(name),
                kind: kind.clone(),
                line_text: String::from("test"),
                scope: None,
            };
            assert_eq!(loc.kind, kind);
        }
    }

    #[test]
    fn test_symbol_location_edge_cases() {
        // Empty path
        let loc = SymbolLocation {
            path: PathBuf::from(""),
            line: 0,
            column: 0,
            name: String::from(""),
            kind: SymbolKind::Other(String::from("")),
            line_text: String::from(""),
            scope: None,
        };
        assert_eq!(loc.path, PathBuf::from(""));
        assert_eq!(loc.line, 0);
        assert_eq!(loc.column, 0);
        assert!(loc.name.is_empty());
        assert!(loc.line_text.is_empty());
    }

    #[test]
    fn test_symbol_location_with_different_kinds() {
        let loc_fn = SymbolLocation {
            path: PathBuf::from("/src/lib.rs"),
            line: 10,
            column: 1,
            name: String::from("test_func"),
            kind: SymbolKind::Function,
            line_text: String::from("fn test_func() {}"),
            scope: None,
        };

        let loc_struct = SymbolLocation {
            path: PathBuf::from("/src/lib.rs"),
            line: 20,
            column: 1,
            name: String::from("TestStruct"),
            kind: SymbolKind::Struct,
            line_text: String::from("struct TestStruct {}"),
            scope: None,
        };

        assert_eq!(loc_fn.kind, SymbolKind::Function);
        assert_eq!(loc_struct.kind, SymbolKind::Struct);
        assert_ne!(loc_fn.kind, loc_struct.kind);
    }

    #[test]
    fn test_symbol_kind_eq_reflexive() {
        let kind = SymbolKind::Function;
        assert_eq!(kind, kind);
    }

    #[test]
    fn test_symbol_kind_eq_symmetric() {
        let kind1 = SymbolKind::Class;
        let kind2 = SymbolKind::Class;
        assert_eq!(kind1, kind2);
        assert_eq!(kind2, kind1);
    }

    #[test]
    fn test_symbol_kind_eq_transitive() {
        let kind1 = SymbolKind::Method;
        let kind2 = SymbolKind::Method;
        let kind3 = SymbolKind::Method;
        assert_eq!(kind1, kind2);
        assert_eq!(kind2, kind3);
        assert_eq!(kind1, kind3);
    }
}
