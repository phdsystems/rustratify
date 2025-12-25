//! # GQL - Git Query Language
//!
//! A SQL-like query language for Git operations.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use swe_gql::{Gql, QueryEngine};
//!
//! #[tokio::main]
//! async fn main() {
//!     // Open a repository
//!     let gql = Gql::open("/path/to/repo").unwrap();
//!
//!     // Execute a query
//!     let commits = gql.execute("SELECT * FROM commits WHERE author = 'elvis' LIMIT 10").await;
//! }
//! ```
//!
//! ## Query Syntax
//!
//! ### SELECT (Read operations)
//!
//! ```sql
//! SELECT * FROM commits WHERE author = 'elvis' AND date > '2025-01-01';
//! SELECT name, ahead, behind FROM branches WHERE remote = 'origin';
//! SELECT file, additions, deletions FROM diff WHERE commit = 'HEAD~1';
//! ```
//!
//! ### INSERT (Write operations)
//!
//! ```sql
//! INSERT INTO commits (message, files) VALUES ('fix bug', ['src/main.rs']);
//! ```
//!
//! ### Git-specific operations
//!
//! ```sql
//! REBASE feature ON main;
//! STASH PUSH 'WIP';
//! CHERRY_PICK abc123, def456;
//! PUSH origin main;
//! PUSH FORCE origin feature;
//! PULL origin main;
//! PULL REBASE;
//! FETCH origin;
//! FETCH PRUNE;
//! ```
//!
//! ## Available Tables
//!
//! - `commits` - Commit history
//! - `branches` - Local and remote branches
//! - `tags` - Repository tags
//! - `diff` - File changes
//! - `blame` - Line-by-line attribution
//! - `status` - Working tree status
//! - `remotes` - Remote repositories
//! - `stashes` - Stash entries

// Re-export core types from gql-spi (via gql-api for convenience)
pub use gql_api::{
    // AST types
    Statement, SelectStatement, InsertStatement, UpdateStatement, DeleteStatement,
    RebaseStatement, StashStatement, CherryPickStatement, MergeStatement, CheckoutStatement,
    PushStatement, PullStatement, FetchStatement,
    Column, Table, Expression, Value,
    // Data types
    CommitRow, BranchRow, TagRow, DiffRow, BlameRow, StatusRow, RemoteRow, StashRow, FileRow, Row,
    // Result types
    QueryResult, QueryStats, ExecutionPlan, PlanStep, WriteResult,
    // Error types
    GqlError, Result,
    // Token types (for advanced usage)
    Token, TokenKind, Span,
};

// Re-export API traits
pub use gql_api::{QueryEngine, QueryOptions, ResultStream, RowStream, StreamOptions};

// Re-export SPI traits for backend implementors
pub use gql_spi::{
    GitBackend, GitCliBackend, BranchUpdates, BisectResult,
    CommitFilter, BranchFilter, TagFilter, DiffFilter, BlameFilter, FileFilter,
};

// Re-export core components
pub use gql_core::{GqlEngine as Gql, Lexer, Parser, Optimizer};
pub use gql_core::backends::{Git2Backend, CliBackend};

/// Convenience function to open a repository
pub fn open(path: impl AsRef<std::path::Path>) -> Result<Gql> {
    Gql::open(path)
}

/// Convenience function to create a new engine without opening a repository
pub fn new() -> Gql {
    Gql::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_engine() {
        let engine = new();
        assert!(engine.repo_path().is_none());
    }

    #[test]
    fn test_parse_select() {
        let engine = new();
        let stmt = engine.parse("SELECT * FROM commits").unwrap();
        assert!(matches!(stmt, Statement::Select(_)));
    }

    #[test]
    fn test_parse_rebase() {
        let engine = new();
        let stmt = engine.parse("REBASE feature ON main").unwrap();
        assert!(matches!(stmt, Statement::Rebase(_)));
    }

    #[test]
    fn test_explain() {
        let engine = new();
        let plan = engine.explain("SELECT * FROM commits WHERE author = 'elvis'").unwrap();
        assert!(!plan.steps.is_empty());
    }

    #[tokio::test]
    async fn test_execute() {
        let engine = new();
        let result = engine.execute("SELECT * FROM branches").await.unwrap();
        // No repo opened, so empty results
        assert!(result.is_empty());
    }
}
