//! Content search provider interface

use async_trait::async_trait;
use fql_common::{FqlError, Result};
use std::path::PathBuf;

/// Options for configuring content search behavior
#[derive(Debug, Clone)]
pub struct SearchOptions {
    /// Whether to perform case-insensitive search
    pub case_insensitive: bool,
    /// Whether to use regex patterns
    pub use_regex: bool,
    /// Maximum number of matches to return
    pub max_matches: Option<usize>,
    /// Number of lines of context before match
    pub context_before: usize,
    /// Number of lines of context after match
    pub context_after: usize,
    /// Whether to include binary files in search
    pub include_binary: bool,
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            case_insensitive: false,
            use_regex: false,
            max_matches: None,
            context_before: 0,
            context_after: 0,
            include_binary: false,
        }
    }
}

/// Represents a match found in file content
#[derive(Debug, Clone)]
pub struct ContentMatch {
    /// Path to the file containing the match
    pub path: PathBuf,
    /// Line number where the match was found (1-indexed)
    pub line_number: usize,
    /// Column number where the match starts (1-indexed)
    pub column: usize,
    /// The full line containing the match
    pub line_text: String,
    /// The matched text
    pub matched_text: String,
    /// Lines of context before the match
    pub context_before: Vec<String>,
    /// Lines of context after the match
    pub context_after: Vec<String>,
}

/// Provider trait for searching file content
#[async_trait]
pub trait ContentSearcher: Send + Sync {
    /// Search for a pattern in the given files
    ///
    /// # Arguments
    /// * `pattern` - The search pattern (literal or regex depending on options)
    /// * `paths` - Files to search in
    /// * `options` - Search configuration options
    ///
    /// # Returns
    /// Vector of matches found across all files
    async fn search(
        &self,
        pattern: &str,
        paths: &[PathBuf],
        options: SearchOptions,
    ) -> Result<Vec<ContentMatch>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_options_default() {
        let opts = SearchOptions::default();
        assert!(!opts.case_insensitive);
        assert!(!opts.use_regex);
        assert_eq!(opts.max_matches, None);
        assert_eq!(opts.context_before, 0);
        assert_eq!(opts.context_after, 0);
        assert!(!opts.include_binary);
    }

    #[test]
    fn test_search_options_all_fields() {
        let opts = SearchOptions {
            case_insensitive: true,
            use_regex: true,
            max_matches: Some(100),
            context_before: 2,
            context_after: 3,
            include_binary: true,
        };
        assert!(opts.case_insensitive);
        assert!(opts.use_regex);
        assert_eq!(opts.max_matches, Some(100));
        assert_eq!(opts.context_before, 2);
        assert_eq!(opts.context_after, 3);
        assert!(opts.include_binary);
    }

    #[test]
    fn test_search_options_clone() {
        let opts1 = SearchOptions {
            case_insensitive: true,
            use_regex: false,
            max_matches: Some(50),
            context_before: 1,
            context_after: 1,
            include_binary: false,
        };
        let opts2 = opts1.clone();
        assert_eq!(opts2.case_insensitive, opts1.case_insensitive);
        assert_eq!(opts2.use_regex, opts1.use_regex);
        assert_eq!(opts2.max_matches, opts1.max_matches);
        assert_eq!(opts2.context_before, opts1.context_before);
        assert_eq!(opts2.context_after, opts1.context_after);
        assert_eq!(opts2.include_binary, opts1.include_binary);
    }

    #[test]
    fn test_content_match_creation() {
        let cm = ContentMatch {
            path: PathBuf::from("/test/file.rs"),
            line_number: 42,
            column: 10,
            line_text: String::from("    fn test() {"),
            matched_text: String::from("test"),
            context_before: vec![String::from("// Comment")],
            context_after: vec![String::from("        println!(\"hello\");")],
        };
        assert_eq!(cm.path, PathBuf::from("/test/file.rs"));
        assert_eq!(cm.line_number, 42);
        assert_eq!(cm.column, 10);
        assert_eq!(cm.line_text, "    fn test() {");
        assert_eq!(cm.matched_text, "test");
        assert_eq!(cm.context_before.len(), 1);
        assert_eq!(cm.context_after.len(), 1);
    }

    #[test]
    fn test_content_match_no_context() {
        let cm = ContentMatch {
            path: PathBuf::from("/src/main.rs"),
            line_number: 1,
            column: 1,
            line_text: String::from("fn main() {"),
            matched_text: String::from("main"),
            context_before: vec![],
            context_after: vec![],
        };
        assert!(cm.context_before.is_empty());
        assert!(cm.context_after.is_empty());
    }

    #[test]
    fn test_content_match_clone() {
        let cm1 = ContentMatch {
            path: PathBuf::from("/test/file.rs"),
            line_number: 10,
            column: 5,
            line_text: String::from("let x = 42;"),
            matched_text: String::from("x"),
            context_before: vec![String::from("// Before")],
            context_after: vec![String::from("// After")],
        };
        let cm2 = cm1.clone();
        assert_eq!(cm2.path, cm1.path);
        assert_eq!(cm2.line_number, cm1.line_number);
        assert_eq!(cm2.column, cm1.column);
        assert_eq!(cm2.line_text, cm1.line_text);
        assert_eq!(cm2.matched_text, cm1.matched_text);
        assert_eq!(cm2.context_before, cm1.context_before);
        assert_eq!(cm2.context_after, cm1.context_after);
    }

    #[test]
    fn test_search_options_edge_cases() {
        // Zero max matches
        let opts = SearchOptions {
            max_matches: Some(0),
            ..Default::default()
        };
        assert_eq!(opts.max_matches, Some(0));

        // Large context values
        let opts = SearchOptions {
            context_before: 1000,
            context_after: 1000,
            ..Default::default()
        };
        assert_eq!(opts.context_before, 1000);
        assert_eq!(opts.context_after, 1000);
    }

    #[test]
    fn test_content_match_empty_strings() {
        let cm = ContentMatch {
            path: PathBuf::from(""),
            line_number: 0,
            column: 0,
            line_text: String::from(""),
            matched_text: String::from(""),
            context_before: vec![],
            context_after: vec![],
        };
        assert_eq!(cm.path, PathBuf::from(""));
        assert_eq!(cm.line_number, 0);
        assert_eq!(cm.column, 0);
        assert!(cm.line_text.is_empty());
        assert!(cm.matched_text.is_empty());
    }
}
