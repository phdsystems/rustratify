//! L4 Core: Provider Implementations
//!
//! Concrete implementations of L2 SPI traits.
//! These are reference implementations included with the framework.

pub mod csv;
pub mod json;
pub mod markdown;
pub mod yaml;

// Re-export implementations
pub use csv::CsvProcessor;
pub use json::JsonProcessor;
pub use markdown::MarkdownProcessor;
pub use yaml::YamlProcessor;
