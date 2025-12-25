//! GQL Executor - Query execution engine

use async_trait::async_trait;
use gql_api::{QueryEngine, QueryOptions};
use gql_common::{ExecutionPlan, GqlError, QueryResult, Result, Statement};
use std::path::{Path, PathBuf};

use crate::{Lexer, Optimizer, Parser};

/// GQL query engine implementation
pub struct GqlEngine {
    repo_path: Option<PathBuf>,
}

impl GqlEngine {
    /// Create a new GQL engine
    pub fn new() -> Self {
        Self { repo_path: None }
    }

    /// Open a repository at the given path
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if !path.exists() {
            return Err(GqlError::RepositoryNotFound(
                path.display().to_string(),
            ));
        }

        // Check if it's a git repository
        let git_dir = path.join(".git");
        if !git_dir.exists() && !path.join("HEAD").exists() {
            return Err(GqlError::NotARepository(path.display().to_string()));
        }

        Ok(Self {
            repo_path: Some(path.to_path_buf()),
        })
    }

    /// Parse and validate a query
    pub fn parse_query(&self, query: &str) -> Result<Statement> {
        let mut lexer = Lexer::new(query);
        let tokens = lexer.tokenize()?;
        let mut parser = Parser::new(tokens);
        parser.parse()
    }

    /// Execute a parsed statement
    pub async fn execute_statement(&self, stmt: &Statement) -> Result<QueryResult> {
        // For now, return empty results
        // Full implementation will delegate to backends
        match stmt {
            Statement::Select(_select) => {
                // TODO: Implement select execution
                Ok(QueryResult::empty())
            }
            Statement::Insert(_insert) => {
                // TODO: Implement insert execution
                Ok(QueryResult::empty())
            }
            Statement::Update(_update) => {
                // TODO: Implement update execution
                Ok(QueryResult::empty())
            }
            Statement::Delete(_delete) => {
                // TODO: Implement delete execution
                Ok(QueryResult::empty())
            }
            Statement::Rebase(rebase) => {
                Err(GqlError::RequiresCli(format!(
                    "REBASE {} ON {}",
                    rebase.branch, rebase.onto
                )))
            }
            Statement::Stash(_stash) => {
                Err(GqlError::RequiresCli("STASH operation".to_string()))
            }
            Statement::CherryPick(cp) => {
                Err(GqlError::RequiresCli(format!(
                    "CHERRY_PICK {:?}",
                    cp.commits
                )))
            }
            Statement::Merge(merge) => {
                Err(GqlError::RequiresCli(format!("MERGE {}", merge.branch)))
            }
            Statement::Checkout(checkout) => {
                // TODO: Implement checkout via git2
                Ok(QueryResult::empty())
            }
            Statement::Push(push) => {
                let remote = push.remote.as_deref().unwrap_or("origin");
                let branch = push.branch.as_deref().unwrap_or("HEAD");
                let force_str = if push.force { " --force" } else { "" };
                Err(GqlError::RequiresCli(format!(
                    "PUSH {} {}{}",
                    remote, branch, force_str
                )))
            }
            Statement::Pull(pull) => {
                let remote = pull.remote.as_deref().unwrap_or("");
                let branch = pull.branch.as_deref().unwrap_or("");
                let rebase_str = if pull.rebase { " --rebase" } else { "" };
                Err(GqlError::RequiresCli(format!(
                    "PULL {} {}{}",
                    remote, branch, rebase_str
                ).trim().to_string()))
            }
            Statement::Fetch(fetch) => {
                let remote = fetch.remote.as_deref().unwrap_or("--all");
                let prune_str = if fetch.prune { " --prune" } else { "" };
                Err(GqlError::RequiresCli(format!(
                    "FETCH {}{}",
                    remote, prune_str
                )))
            }
        }
    }
}

impl Default for GqlEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl QueryEngine for GqlEngine {
    async fn execute(&self, query: &str) -> Result<QueryResult> {
        self.execute_with_options(query, QueryOptions::default()).await
    }

    async fn execute_with_options(
        &self,
        query: &str,
        _options: QueryOptions,
    ) -> Result<QueryResult> {
        let mut stmt = self.parse_query(query)?;

        // Optimize the query
        let optimizer = Optimizer::new();
        optimizer.optimize(&mut stmt);

        // Execute
        self.execute_statement(&stmt).await
    }

    fn validate(&self, query: &str) -> Result<Statement> {
        self.parse_query(query)
    }

    fn parse(&self, query: &str) -> Result<Statement> {
        self.parse_query(query)
    }

    fn explain(&self, query: &str) -> Result<ExecutionPlan> {
        let stmt = self.parse_query(query)?;
        let optimizer = Optimizer::new();
        Ok(optimizer.explain(&stmt))
    }

    fn repo_path(&self) -> Option<&Path> {
        self.repo_path.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_new() {
        let engine = GqlEngine::new();
        assert!(engine.repo_path.is_none());
    }

    #[test]
    fn test_parse_query() {
        let engine = GqlEngine::new();
        let stmt = engine.parse_query("SELECT * FROM commits").unwrap();
        assert!(matches!(stmt, Statement::Select(_)));
    }

    #[test]
    fn test_validate() {
        let engine = GqlEngine::new();
        assert!(engine.validate("SELECT * FROM commits").is_ok());
        assert!(engine.validate("INVALID QUERY").is_err());
    }

    #[test]
    fn test_explain() {
        let engine = GqlEngine::new();
        let plan = engine.explain("SELECT * FROM commits WHERE author = 'elvis'").unwrap();
        assert!(!plan.steps.is_empty());
    }

    #[tokio::test]
    async fn test_execute_select() {
        let engine = GqlEngine::new();
        let result = engine.execute("SELECT * FROM commits").await.unwrap();
        assert!(result.is_empty()); // No repo opened, so empty results
    }

    #[tokio::test]
    async fn test_execute_rebase_requires_cli() {
        let engine = GqlEngine::new();
        let result = engine.execute("REBASE feature ON main").await;
        assert!(matches!(result, Err(GqlError::RequiresCli(_))));
    }
}
