//! fql - File Query Language
//!
//! SQL-like queries for files and code.
//!
//! # Example
//!
//! ```rust,no_run
//! use fql::{Fql, QueryEngine};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let fql = Fql::open(".")?;
//!     let result = fql.execute("SELECT * FROM files WHERE ext = 'rs' LIMIT 10").await?;
//!     println!("{:?}", result);
//!     Ok(())
//! }
//! ```

use async_trait::async_trait;
use std::path::{Path, PathBuf};

// Re-export core types
pub use ql_api::{QueryEngine, QueryOptions, QueryResult, QlError, Result};
pub use ql_core::{Lexer, Parser, Optimizer, Statement};

/// File Query Language engine
pub struct Fql {
    path: PathBuf,
}

impl Fql {
    /// Open a directory for file queries
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if !path.exists() {
            return Err(QlError::PathNotFound(path.display().to_string()));
        }
        Ok(Self { path: path.to_path_buf() })
    }

    /// Parse a query without executing
    pub fn parse(&self, query: &str) -> Result<Statement> {
        let mut lexer = Lexer::new(query);
        let tokens = lexer.tokenize()?;
        let mut parser = Parser::new(tokens);
        parser.parse()
    }
}

#[async_trait]
impl QueryEngine for Fql {
    async fn execute(&self, query: &str) -> Result<QueryResult> {
        self.execute_with_options(query, QueryOptions::default()).await
    }

    async fn execute_with_options(&self, query: &str, _options: QueryOptions) -> Result<QueryResult> {
        let stmt = self.parse(query)?;

        // TODO: Execute against file backends (walkdir, ripgrep, tree-sitter)
        match stmt {
            Statement::Select(_) => Ok(QueryResult::empty()),
            _ => Err(QlError::Other("FQL only supports SELECT".to_string())),
        }
    }

    fn validate(&self, query: &str) -> Result<()> {
        self.parse(query)?;
        Ok(())
    }

    fn path(&self) -> Option<&Path> {
        Some(&self.path)
    }
}

// Domain-specific row types

/// File row
#[derive(Debug, Clone)]
pub struct FileRow {
    pub path: String,
    pub name: String,
    pub ext: Option<String>,
    pub is_dir: bool,
    pub size: u64,
    pub modified: String,
}

/// Symbol row (from tree-sitter)
#[derive(Debug, Clone)]
pub struct SymbolRow {
    pub name: String,
    pub kind: String,
    pub path: String,
    pub line: usize,
    pub column: usize,
}

/// Reference row
#[derive(Debug, Clone)]
pub struct ReferenceRow {
    pub symbol: String,
    pub path: String,
    pub line: usize,
    pub context: String,
}

/// Import row
#[derive(Debug, Clone)]
pub struct ImportRow {
    pub module: String,
    pub path: String,
    pub line: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_select_files() {
        let fql = Fql { path: PathBuf::from(".") };
        let stmt = fql.parse("SELECT * FROM files").unwrap();
        assert!(matches!(stmt, Statement::Select(_)));
    }

    #[test]
    fn test_parse_select_symbols() {
        let fql = Fql { path: PathBuf::from(".") };
        let stmt = fql.parse("SELECT * FROM symbols WHERE kind = 'function'").unwrap();
        assert!(matches!(stmt, Statement::Select(_)));
    }

    #[test]
    fn test_parse_select_references() {
        let fql = Fql { path: PathBuf::from(".") };
        let stmt = fql.parse("SELECT * FROM references WHERE symbol = 'main'").unwrap();
        assert!(matches!(stmt, Statement::Select(_)));
    }

    #[test]
    fn test_parse_select_imports() {
        let fql = Fql { path: PathBuf::from(".") };
        let stmt = fql.parse("SELECT * FROM imports LIMIT 100").unwrap();
        assert!(matches!(stmt, Statement::Select(_)));
    }

    #[test]
    fn test_parse_select_with_order() {
        let fql = Fql { path: PathBuf::from(".") };
        let stmt = fql.parse("SELECT name, size FROM files ORDER BY size DESC").unwrap();
        if let Statement::Select(s) = stmt {
            assert!(s.order_by.is_some());
        } else {
            panic!("expected SELECT");
        }
    }

    #[test]
    fn test_validate_valid_query() {
        let fql = Fql { path: PathBuf::from(".") };
        assert!(fql.validate("SELECT * FROM files").is_ok());
    }

    #[test]
    fn test_validate_invalid_query() {
        let fql = Fql { path: PathBuf::from(".") };
        assert!(fql.validate("INVALID QUERY").is_err());
    }

    #[test]
    fn test_path() {
        let fql = Fql { path: PathBuf::from("/tmp") };
        assert_eq!(fql.path(), Some(Path::new("/tmp")));
    }

    #[tokio::test]
    async fn test_execute_select() {
        let fql = Fql { path: PathBuf::from(".") };
        let result = fql.execute("SELECT * FROM files").await.unwrap();
        assert!(result.is_empty()); // Not implemented yet
    }

    #[tokio::test]
    async fn test_execute_rejects_non_select() {
        let fql = Fql { path: PathBuf::from(".") };
        let result = fql.execute("PUSH origin main").await;
        assert!(result.is_err());
    }

    #[test]
    fn test_file_row() {
        let row = FileRow {
            path: "/src/main.rs".to_string(),
            name: "main.rs".to_string(),
            ext: Some("rs".to_string()),
            is_dir: false,
            size: 1024,
            modified: "2025-01-01".to_string(),
        };
        assert_eq!(row.name, "main.rs");
        assert_eq!(row.ext, Some("rs".to_string()));
    }

    #[test]
    fn test_symbol_row() {
        let row = SymbolRow {
            name: "main".to_string(),
            kind: "function".to_string(),
            path: "src/main.rs".to_string(),
            line: 10,
            column: 1,
        };
        assert_eq!(row.kind, "function");
    }
}
