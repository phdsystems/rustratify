//! Markdown file processor implementation

use super::FileProcessor;
use crate::common::ProcessingResult;
use rustratify::Provider;
use std::any::Any;

/// Processor for Markdown files
#[derive(Debug)]
pub struct MarkdownProcessor {
    name: String,
}

impl MarkdownProcessor {
    /// Create a new Markdown processor
    pub fn new() -> Self {
        Self {
            name: "markdown-processor".to_string(),
        }
    }
}

impl Default for MarkdownProcessor {
    fn default() -> Self {
        Self::new()
    }
}

impl FileProcessor for MarkdownProcessor {
    fn process(&self, content: &str) -> Result<ProcessingResult, String> {
        let lines = content.lines().count();
        let words = content.split_whitespace().count();
        let chars = content.chars().count();

        // Simple analysis
        let headers = content.lines().filter(|l| l.starts_with('#')).count();
        let code_blocks = content.matches("```").count() / 2;
        let links = content.matches("](").count();

        // Manually construct JSON metadata
        let metadata = format!(
            "{{\n  \"lines\": {},\n  \"words\": {},\n  \"characters\": {},\n  \"headers\": {},\n  \"code_blocks\": {},\n  \"links\": {}\n}}",
            lines, words, chars, headers, code_blocks, links
        );

        Ok(ProcessingResult {
            processor: self.name.clone(),
            file_type: "Markdown".to_string(),
            status: "success".to_string(),
            output: content.to_string(),
            metadata,
        })
    }
}

impl Provider for MarkdownProcessor {
    fn name(&self) -> &str {
        &self.name
    }

    fn extensions(&self) -> &[&str] {
        &[".md", ".markdown"]
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
