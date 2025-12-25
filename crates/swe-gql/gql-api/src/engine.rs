//! Query engine trait

use async_trait::async_trait;
use gql_common::{ExecutionPlan, GqlError, QueryResult, Statement};

/// Options for query execution
#[derive(Debug, Clone, Default)]
pub struct QueryOptions {
    /// Maximum number of rows to return
    pub limit: Option<usize>,
    /// Number of rows to skip
    pub offset: Option<usize>,
    /// Timeout in milliseconds
    pub timeout_ms: Option<u64>,
    /// Include execution statistics
    pub include_stats: bool,
    /// Enable query caching
    pub use_cache: bool,
}

impl QueryOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn with_offset(mut self, offset: usize) -> Self {
        self.offset = Some(offset);
        self
    }

    pub fn with_timeout(mut self, timeout_ms: u64) -> Self {
        self.timeout_ms = Some(timeout_ms);
        self
    }

    pub fn with_stats(mut self) -> Self {
        self.include_stats = true;
        self
    }

    pub fn with_cache(mut self) -> Self {
        self.use_cache = true;
        self
    }
}

/// Main query engine interface
#[async_trait]
pub trait QueryEngine: Send + Sync {
    /// Execute a GQL query string
    async fn execute(&self, query: &str) -> Result<QueryResult, GqlError>;

    /// Execute a query with options
    async fn execute_with_options(
        &self,
        query: &str,
        options: QueryOptions,
    ) -> Result<QueryResult, GqlError>;

    /// Validate query syntax without executing
    fn validate(&self, query: &str) -> Result<Statement, GqlError>;

    /// Parse a query string into an AST
    fn parse(&self, query: &str) -> Result<Statement, GqlError>;

    /// Explain the execution plan for a query
    fn explain(&self, query: &str) -> Result<ExecutionPlan, GqlError>;

    /// Get the repository path
    fn repo_path(&self) -> Option<&std::path::Path>;
}
