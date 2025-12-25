//! File processor provider trait
//!
//! Extends the base Provider trait with file processing capabilities.

use crate::common::ProcessingResult;
use crate::Provider;

/// File processor provider trait
///
/// Extends the base Provider trait with file processing capabilities.
/// Implementations should handle specific file formats (CSV, JSON, YAML, etc.)
pub trait FileProcessor: Provider {
    /// Process file content and return structured data
    ///
    /// # Errors
    ///
    /// Returns an error string if the content cannot be parsed or processed.
    fn process(&self, content: &str) -> Result<ProcessingResult, String>;

    /// Validate if content can be processed
    fn can_process(&self, content: &str) -> bool {
        self.process(content).is_ok()
    }
}
