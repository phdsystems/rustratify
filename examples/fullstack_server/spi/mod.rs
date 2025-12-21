//! SPI Layer (L2) - Service Provider Interface
//!
//! This layer defines extension points for the application. It provides
//! the FileProcessor trait and concrete implementations for different file types.
//!
//! Dependencies: common (for DTOs)

use crate::common::ProcessingResult;
use rustratify::Provider;
use std::any::Any;

/// Trait for file processors that extends the base Provider trait
pub trait FileProcessor: Provider {
    /// Process file content and return a result
    fn process(&self, content: &str) -> Result<ProcessingResult, String>;
}

// Re-export processor implementations
mod csv_processor;
mod json_processor;
mod markdown_processor;
mod yaml_processor;

pub use csv_processor::CsvProcessor;
pub use json_processor::JsonProcessor;
pub use markdown_processor::MarkdownProcessor;
pub use yaml_processor::YamlProcessor;
