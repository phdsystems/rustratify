use async_trait::async_trait;
use fql_common::{FqlError, QueryResult};
use std::path::PathBuf;

/// Options for configuring query execution behavior
#[derive(Debug, Clone)]
pub struct QueryOptions {
    /// Maximum number of results to return
    pub limit: Option<usize>,

    /// Number of results to skip before returning matches
    pub offset: Option<usize>,

    /// Root directory for the search (defaults to current directory)
    pub root_path: Option<PathBuf>,

    /// Whether to include hidden files and directories in search
    pub include_hidden: bool,
}

impl Default for QueryOptions {
    fn default() -> Self {
        Self {
            limit: None,
            offset: None,
            root_path: None,
            include_hidden: false,
        }
    }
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

    pub fn with_root_path(mut self, path: PathBuf) -> Self {
        self.root_path = Some(path);
        self
    }

    pub fn with_include_hidden(mut self, include: bool) -> Self {
        self.include_hidden = include;
        self
    }
}

/// Core trait for FQL query execution engines
///
/// This trait defines the consumer-facing API for executing FQL queries.
/// Implementations should handle query parsing, validation, and execution.
#[async_trait]
pub trait QueryEngine: Send + Sync {
    /// Parse and execute an FQL query string
    ///
    /// # Arguments
    /// * `query` - The FQL query string to execute
    ///
    /// # Returns
    /// * `Ok(QueryResult)` - The query results on success
    /// * `Err(FqlError)` - Parse or execution error
    async fn execute(&self, query: &str) -> Result<QueryResult, FqlError>;

    /// Execute query with custom options (limit, offset, etc.)
    ///
    /// # Arguments
    /// * `query` - The FQL query string to execute
    /// * `options` - Query execution options (limit, offset, root path, etc.)
    ///
    /// # Returns
    /// * `Ok(QueryResult)` - The query results on success
    /// * `Err(FqlError)` - Parse or execution error
    async fn execute_with_options(
        &self,
        query: &str,
        options: QueryOptions,
    ) -> Result<QueryResult, FqlError>;

    /// Validate query syntax without executing
    ///
    /// This method checks if the query is syntactically valid without
    /// performing any actual search operations. Useful for providing
    /// immediate feedback in UI components.
    ///
    /// # Arguments
    /// * `query` - The FQL query string to validate
    ///
    /// # Returns
    /// * `Ok(())` - Query is syntactically valid
    /// * `Err(FqlError)` - Parse error with details
    fn validate(&self, query: &str) -> Result<(), FqlError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_query_options_default() {
        let opts = QueryOptions::default();

        assert!(opts.limit.is_none());
        assert!(opts.offset.is_none());
        assert!(opts.root_path.is_none());
        assert!(!opts.include_hidden);
    }

    #[test]
    fn test_query_options_new() {
        let opts = QueryOptions::new();

        assert!(opts.limit.is_none());
        assert!(opts.offset.is_none());
        assert!(opts.root_path.is_none());
        assert!(!opts.include_hidden);
    }

    #[test]
    fn test_query_options_with_limit() {
        let opts = QueryOptions::new().with_limit(100);

        assert_eq!(opts.limit, Some(100));
    }

    #[test]
    fn test_query_options_with_offset() {
        let opts = QueryOptions::new().with_offset(50);

        assert_eq!(opts.offset, Some(50));
    }

    #[test]
    fn test_query_options_with_root_path() {
        let opts = QueryOptions::new().with_root_path(PathBuf::from("/src"));

        assert_eq!(opts.root_path, Some(PathBuf::from("/src")));
    }

    #[test]
    fn test_query_options_with_include_hidden() {
        let opts = QueryOptions::new().with_include_hidden(true);

        assert!(opts.include_hidden);
    }

    #[test]
    fn test_query_options_builder_chain() {
        let opts = QueryOptions::new()
            .with_limit(50)
            .with_offset(10)
            .with_root_path(PathBuf::from("/project"))
            .with_include_hidden(true);

        assert_eq!(opts.limit, Some(50));
        assert_eq!(opts.offset, Some(10));
        assert_eq!(opts.root_path, Some(PathBuf::from("/project")));
        assert!(opts.include_hidden);
    }

    #[test]
    fn test_query_options_clone() {
        let opts = QueryOptions::new()
            .with_limit(100)
            .with_root_path(PathBuf::from("/test"));
        let cloned = opts.clone();

        assert_eq!(opts.limit, cloned.limit);
        assert_eq!(opts.root_path, cloned.root_path);
    }

    #[test]
    fn test_query_options_debug() {
        let opts = QueryOptions::new().with_limit(10);
        let debug_str = format!("{:?}", opts);

        assert!(debug_str.contains("QueryOptions"));
        assert!(debug_str.contains("limit"));
    }
}
