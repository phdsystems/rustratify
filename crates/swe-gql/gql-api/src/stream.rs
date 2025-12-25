//! Streaming result interface

use gql_common::{GqlError, Row};
use std::pin::Pin;
use tokio_stream::Stream;

/// Type alias for a boxed stream of rows
pub type RowStream = Pin<Box<dyn Stream<Item = Result<Row, GqlError>> + Send>>;

/// Streaming query results for large datasets
pub trait ResultStream: Send + Sync {
    /// Execute a query and return a stream of rows
    fn execute_stream(&self, query: &str) -> RowStream;

    /// Execute a query with options and return a stream
    fn execute_stream_with_options(
        &self,
        query: &str,
        options: StreamOptions,
    ) -> RowStream;
}

/// Options for streaming queries
#[derive(Debug, Clone, Default)]
pub struct StreamOptions {
    /// Buffer size for the stream
    pub buffer_size: Option<usize>,
    /// Timeout per batch in milliseconds
    pub batch_timeout_ms: Option<u64>,
}

impl StreamOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_buffer_size(mut self, size: usize) -> Self {
        self.buffer_size = Some(size);
        self
    }

    pub fn with_batch_timeout(mut self, timeout_ms: u64) -> Self {
        self.batch_timeout_ms = Some(timeout_ms);
        self
    }
}
