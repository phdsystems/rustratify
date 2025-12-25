//! Query engine trait

use async_trait::async_trait;
use crate::{QueryResult, Result};

/// Options for query execution
#[derive(Debug, Clone, Default)]
pub struct QueryOptions {
    /// Maximum number of rows to return
    pub limit: Option<usize>,
    /// Number of rows to skip
    pub offset: Option<usize>,
    /// Timeout in milliseconds
    pub timeout_ms: Option<u64>,
}

/// Query engine trait - implemented by facades (gql, fql)
#[async_trait]
pub trait QueryEngine: Send + Sync {
    /// Execute a query string
    async fn execute(&self, query: &str) -> Result<QueryResult>;

    /// Execute with options
    async fn execute_with_options(&self, query: &str, options: QueryOptions) -> Result<QueryResult>;

    /// Validate query syntax without executing
    fn validate(&self, query: &str) -> Result<()>;

    /// Get the path this engine operates on
    fn path(&self) -> Option<&std::path::Path>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_query_options_default() {
        let opts = QueryOptions::default();
        assert!(opts.limit.is_none());
        assert!(opts.offset.is_none());
        assert!(opts.timeout_ms.is_none());
    }

    #[test]
    fn test_query_options_with_limit() {
        let opts = QueryOptions {
            limit: Some(100),
            offset: None,
            timeout_ms: None,
        };
        assert_eq!(opts.limit, Some(100));
    }

    #[test]
    fn test_query_options_with_offset() {
        let opts = QueryOptions {
            limit: None,
            offset: Some(50),
            timeout_ms: None,
        };
        assert_eq!(opts.offset, Some(50));
    }

    #[test]
    fn test_query_options_with_timeout() {
        let opts = QueryOptions {
            limit: None,
            offset: None,
            timeout_ms: Some(5000),
        };
        assert_eq!(opts.timeout_ms, Some(5000));
    }

    #[test]
    fn test_query_options_full() {
        let opts = QueryOptions {
            limit: Some(10),
            offset: Some(20),
            timeout_ms: Some(1000),
        };
        assert_eq!(opts.limit, Some(10));
        assert_eq!(opts.offset, Some(20));
        assert_eq!(opts.timeout_ms, Some(1000));
    }
}
