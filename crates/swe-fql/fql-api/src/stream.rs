use fql_common::{FileMatch, FqlError};
use std::pin::Pin;
use tokio_stream::Stream;

/// Trait for streaming query results
///
/// This trait provides a streaming interface for FQL query execution,
/// allowing results to be processed incrementally as they are found.
/// This is particularly useful for large result sets or real-time
/// search experiences.
pub trait ResultStream: Send {
    /// Execute query and return streaming results
    ///
    /// Returns a stream of FileMatch items that are produced as the
    /// query executes. This allows for progressive rendering and
    /// early termination of queries.
    ///
    /// # Arguments
    /// * `query` - The FQL query string to execute
    ///
    /// # Returns
    /// A pinned, boxed stream that yields `Result<FileMatch, FqlError>`
    /// items. The stream will yield items as they are found and will
    /// complete when the query finishes or encounters an error.
    fn execute_stream(
        &self,
        query: &str,
    ) -> Pin<Box<dyn Stream<Item = Result<FileMatch, FqlError>> + Send>>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::pin::Pin;
    use tokio_stream::Stream;

    // Test that the trait is object-safe by creating a mock implementation
    struct MockResultStream;

    impl ResultStream for MockResultStream {
        fn execute_stream(
            &self,
            _query: &str,
        ) -> Pin<Box<dyn Stream<Item = Result<FileMatch, FqlError>> + Send>> {
            Box::pin(tokio_stream::empty())
        }
    }

    #[test]
    fn test_result_stream_can_be_implemented() {
        let _stream: Box<dyn ResultStream> = Box::new(MockResultStream);
    }

    #[test]
    fn test_mock_stream_creation() {
        let mock = MockResultStream;
        let _stream = mock.execute_stream("test query");
    }
}
