//! gql - Git Query Language
//!
//! SQL-like queries for Git repositories.
//!
//! # Example
//!
//! ```rust,no_run
//! use gql::{Gql, QueryEngine};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let gql = Gql::open(".")?;
//!     let result = gql.execute("SELECT * FROM commits LIMIT 5").await?;
//!     println!("{:?}", result);
//!     Ok(())
//! }
//! ```

use async_trait::async_trait;
use std::path::{Path, PathBuf};

// Re-export core types
pub use ql_api::{QueryEngine, QueryOptions, QueryResult, QlError, Result};
pub use ql_core::{Lexer, Parser, Optimizer, Statement};

/// Git Query Language engine
pub struct Gql {
    path: PathBuf,
}

impl Gql {
    /// Open a Git repository
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if !path.exists() {
            return Err(QlError::PathNotFound(path.display().to_string()));
        }
        // Check for .git directory
        let git_dir = path.join(".git");
        if !git_dir.exists() && !path.join("HEAD").exists() {
            return Err(QlError::NotARepository(path.display().to_string()));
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
impl QueryEngine for Gql {
    async fn execute(&self, query: &str) -> Result<QueryResult> {
        self.execute_with_options(query, QueryOptions::default()).await
    }

    async fn execute_with_options(&self, query: &str, _options: QueryOptions) -> Result<QueryResult> {
        let stmt = self.parse(query)?;

        // TODO: Execute against git2 or CLI backend
        match stmt {
            Statement::Select(_) => Ok(QueryResult::empty()),
            Statement::Push(p) => Err(QlError::RequiresCli(format!("PUSH {:?} {:?}", p.remote, p.branch))),
            Statement::Pull(p) => Err(QlError::RequiresCli(format!("PULL {:?} {:?}", p.remote, p.branch))),
            Statement::Fetch(f) => Err(QlError::RequiresCli(format!("FETCH {:?}", f.remote))),
            Statement::Rebase(r) => Err(QlError::RequiresCli(format!("REBASE {} ON {}", r.branch, r.onto))),
            Statement::Merge(m) => Err(QlError::RequiresCli(format!("MERGE {}", m.branch))),
            Statement::Stash(_) => Err(QlError::RequiresCli("STASH".to_string())),
            Statement::CherryPick(c) => Err(QlError::RequiresCli(format!("CHERRY_PICK {:?}", c.commits))),
            Statement::Checkout(_) => Ok(QueryResult::empty()),
            _ => Err(QlError::Other("unsupported operation".to_string())),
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

/// Commit row
#[derive(Debug, Clone)]
pub struct CommitRow {
    pub id: String,
    pub message: String,
    pub author: String,
    pub email: String,
    pub date: String,
}

/// Branch row
#[derive(Debug, Clone)]
pub struct BranchRow {
    pub name: String,
    pub is_head: bool,
    pub upstream: Option<String>,
    pub ahead: usize,
    pub behind: usize,
}

/// Tag row
#[derive(Debug, Clone)]
pub struct TagRow {
    pub name: String,
    pub commit: String,
    pub message: Option<String>,
}

/// Status row
#[derive(Debug, Clone)]
pub struct StatusRow {
    pub path: String,
    pub status: String,
    pub staged: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_select() {
        let gql = Gql { path: PathBuf::from(".") };
        let stmt = gql.parse("SELECT * FROM commits").unwrap();
        assert!(matches!(stmt, Statement::Select(_)));
    }

    #[test]
    fn test_parse_push() {
        let gql = Gql { path: PathBuf::from(".") };
        let stmt = gql.parse("PUSH origin main").unwrap();
        assert!(matches!(stmt, Statement::Push(_)));
    }

    #[test]
    fn test_parse_pull_rebase() {
        let gql = Gql { path: PathBuf::from(".") };
        let stmt = gql.parse("PULL REBASE").unwrap();
        if let Statement::Pull(p) = stmt {
            assert!(p.rebase);
        } else {
            panic!("expected PULL");
        }
    }

    #[test]
    fn test_parse_select_branches() {
        let gql = Gql { path: PathBuf::from(".") };
        let stmt = gql.parse("SELECT * FROM branches WHERE is_head = true").unwrap();
        assert!(matches!(stmt, Statement::Select(_)));
    }

    #[test]
    fn test_parse_select_tags() {
        let gql = Gql { path: PathBuf::from(".") };
        let stmt = gql.parse("SELECT name, commit FROM tags LIMIT 10").unwrap();
        assert!(matches!(stmt, Statement::Select(_)));
    }

    #[test]
    fn test_parse_fetch() {
        let gql = Gql { path: PathBuf::from(".") };
        let stmt = gql.parse("FETCH PRUNE origin").unwrap();
        if let Statement::Fetch(f) = stmt {
            assert!(f.prune);
            assert_eq!(f.remote, Some("origin".to_string()));
        } else {
            panic!("expected FETCH");
        }
    }

    #[test]
    fn test_parse_rebase() {
        let gql = Gql { path: PathBuf::from(".") };
        let stmt = gql.parse("REBASE feature ON main").unwrap();
        if let Statement::Rebase(r) = stmt {
            assert_eq!(r.branch, "feature");
            assert_eq!(r.onto, "main");
        } else {
            panic!("expected REBASE");
        }
    }

    #[test]
    fn test_parse_merge() {
        let gql = Gql { path: PathBuf::from(".") };
        let stmt = gql.parse("MERGE feature").unwrap();
        if let Statement::Merge(m) = stmt {
            assert_eq!(m.branch, "feature");
        } else {
            panic!("expected MERGE");
        }
    }

    #[test]
    fn test_parse_checkout() {
        let gql = Gql { path: PathBuf::from(".") };
        let stmt = gql.parse("CHECKOUT main").unwrap();
        if let Statement::Checkout(c) = stmt {
            assert_eq!(c.target, "main");
        } else {
            panic!("expected CHECKOUT");
        }
    }

    #[test]
    fn test_parse_stash() {
        let gql = Gql { path: PathBuf::from(".") };
        let stmt = gql.parse("STASH PUSH 'WIP'").unwrap();
        assert!(matches!(stmt, Statement::Stash(_)));
    }

    #[test]
    fn test_parse_cherry_pick() {
        let gql = Gql { path: PathBuf::from(".") };
        let stmt = gql.parse("CHERRY_PICK abc123").unwrap();
        if let Statement::CherryPick(c) = stmt {
            assert_eq!(c.commits, vec!["abc123".to_string()]);
        } else {
            panic!("expected CHERRY_PICK");
        }
    }

    #[test]
    fn test_validate_valid() {
        let gql = Gql { path: PathBuf::from(".") };
        assert!(gql.validate("SELECT * FROM commits").is_ok());
    }

    #[test]
    fn test_validate_invalid() {
        let gql = Gql { path: PathBuf::from(".") };
        assert!(gql.validate("NOT A VALID QUERY").is_err());
    }

    #[test]
    fn test_path() {
        let gql = Gql { path: PathBuf::from("/repo") };
        assert_eq!(gql.path(), Some(Path::new("/repo")));
    }

    #[tokio::test]
    async fn test_execute_select_returns_empty() {
        let gql = Gql { path: PathBuf::from(".") };
        let result = gql.execute("SELECT * FROM commits").await.unwrap();
        assert!(result.is_empty());
    }

    #[tokio::test]
    async fn test_execute_push_requires_cli() {
        let gql = Gql { path: PathBuf::from(".") };
        let result = gql.execute("PUSH origin main").await;
        assert!(matches!(result, Err(QlError::RequiresCli(_))));
    }

    #[tokio::test]
    async fn test_execute_pull_requires_cli() {
        let gql = Gql { path: PathBuf::from(".") };
        let result = gql.execute("PULL").await;
        assert!(matches!(result, Err(QlError::RequiresCli(_))));
    }

    #[tokio::test]
    async fn test_execute_fetch_requires_cli() {
        let gql = Gql { path: PathBuf::from(".") };
        let result = gql.execute("FETCH origin").await;
        assert!(matches!(result, Err(QlError::RequiresCli(_))));
    }

    #[tokio::test]
    async fn test_execute_rebase_requires_cli() {
        let gql = Gql { path: PathBuf::from(".") };
        let result = gql.execute("REBASE feature ON main").await;
        assert!(matches!(result, Err(QlError::RequiresCli(_))));
    }

    #[test]
    fn test_commit_row() {
        let row = CommitRow {
            id: "abc123".to_string(),
            message: "Initial commit".to_string(),
            author: "elvis".to_string(),
            email: "elvis@example.com".to_string(),
            date: "2025-01-01".to_string(),
        };
        assert_eq!(row.author, "elvis");
    }

    #[test]
    fn test_branch_row() {
        let row = BranchRow {
            name: "main".to_string(),
            is_head: true,
            upstream: Some("origin/main".to_string()),
            ahead: 0,
            behind: 0,
        };
        assert!(row.is_head);
    }

    #[test]
    fn test_tag_row() {
        let row = TagRow {
            name: "v1.0.0".to_string(),
            commit: "abc123".to_string(),
            message: Some("Release 1.0".to_string()),
        };
        assert_eq!(row.name, "v1.0.0");
    }

    #[test]
    fn test_status_row() {
        let row = StatusRow {
            path: "src/main.rs".to_string(),
            status: "modified".to_string(),
            staged: true,
        };
        assert!(row.staged);
    }
}
