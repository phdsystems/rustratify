//! Syntax - Syntax highlighting and language detection

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HighlightToken {
    pub start: usize,
    pub end: usize,
    pub token_type: String,
    pub modifiers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HighlightedLine {
    pub line: usize,
    pub tokens: Vec<HighlightToken>,
}

pub struct Highlighter {
    language_extensions: HashMap<String, String>,
}

impl Highlighter {
    pub fn new() -> Self {
        let mut extensions = HashMap::new();
        extensions.insert("rs".to_string(), "rust".to_string());
        extensions.insert("ts".to_string(), "typescript".to_string());
        extensions.insert("tsx".to_string(), "typescript".to_string());
        extensions.insert("js".to_string(), "javascript".to_string());
        extensions.insert("jsx".to_string(), "javascript".to_string());
        extensions.insert("py".to_string(), "python".to_string());
        extensions.insert("go".to_string(), "go".to_string());
        extensions.insert("java".to_string(), "java".to_string());
        extensions.insert("c".to_string(), "c".to_string());
        extensions.insert("cpp".to_string(), "cpp".to_string());
        extensions.insert("h".to_string(), "c".to_string());
        extensions.insert("hpp".to_string(), "cpp".to_string());
        extensions.insert("json".to_string(), "json".to_string());
        extensions.insert("toml".to_string(), "toml".to_string());
        extensions.insert("yaml".to_string(), "yaml".to_string());
        extensions.insert("yml".to_string(), "yaml".to_string());
        extensions.insert("md".to_string(), "markdown".to_string());
        extensions.insert("html".to_string(), "html".to_string());
        extensions.insert("css".to_string(), "css".to_string());

        Self {
            language_extensions: extensions,
        }
    }

    pub fn detect_language(&self, path: &str) -> Option<String> {
        let ext = std::path::Path::new(path)
            .extension()
            .and_then(|e| e.to_str())?;

        self.language_extensions.get(ext).cloned()
    }

    pub fn highlight(&self, content: &str, language: &str) -> Vec<HighlightedLine> {
        // Stub implementation - real implementation would use tree-sitter
        content
            .lines()
            .enumerate()
            .map(|(i, _line)| HighlightedLine {
                line: i,
                tokens: Vec::new(),
            })
            .collect()
    }

    pub fn highlight_line(&self, line: &str, language: &str, line_number: usize) -> HighlightedLine {
        // Stub implementation
        let _ = (line, language);
        HighlightedLine {
            line: line_number,
            tokens: Vec::new(),
        }
    }

    pub fn get_supported_languages(&self) -> Vec<String> {
        self.language_extensions.values().cloned().collect()
    }
}

impl Default for Highlighter {
    fn default() -> Self {
        Self::new()
    }
}
