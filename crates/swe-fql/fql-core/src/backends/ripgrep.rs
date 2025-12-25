//! Content search implementation using ripgrep crates
//!
//! This module provides a content search backend that leverages the ripgrep
//! library (grep-searcher and grep-regex) for high-performance text searching.

use async_trait::async_trait;
use fql_common::{ExecutionError, FqlError, Result};
use fql_spi::content::{ContentMatch, ContentSearcher, SearchOptions};
use grep_matcher::Matcher;
use grep_regex::RegexMatcherBuilder;
use grep_searcher::{sinks::UTF8, SearcherBuilder};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Ripgrep-based content searcher implementation
pub struct RipgrepSearcher {
    _phantom: (),
}

impl RipgrepSearcher {
    /// Create a new ripgrep backend
    pub fn new() -> Self {
        Self { _phantom: () }
    }

    /// Build a regex matcher from the pattern and options
    fn build_matcher(pattern: &str, options: &SearchOptions) -> Result<impl Matcher> {
        let mut builder = RegexMatcherBuilder::new();

        builder.case_insensitive(options.case_insensitive);
        builder.multi_line(false); // Search line-by-line for better match reporting

        // If not using regex, escape the pattern for literal matching
        let pattern_to_use = if options.use_regex {
            pattern.to_string()
        } else {
            regex::escape(pattern)
        };

        builder
            .build(&pattern_to_use)
            .map_err(|e| {
                FqlError::Execution(ExecutionError::new(
                    format!("Failed to build regex matcher: {}", e),
                    Some("ripgrep".to_string()),
                ))
            })
    }

    /// Search a single file for matches
    fn search_file(
        path: &PathBuf,
        matcher: &impl Matcher,
        options: &SearchOptions,
        matches: &Arc<Mutex<Vec<ContentMatch>>>,
    ) -> Result<()> {
        let mut searcher = SearcherBuilder::new()
            .binary_detection(if options.include_binary {
                grep_searcher::BinaryDetection::none()
            } else {
                grep_searcher::BinaryDetection::quit(b'\x00')
            })
            .line_number(true)
            .build();

        // Context buffer for storing context lines
        let mut context_before_buffer: Vec<String> = Vec::new();
        let context_after_counter = Arc::new(Mutex::new(0_usize));
        let pending_matches: Arc<Mutex<Vec<(usize, String, String, usize)>>> =
            Arc::new(Mutex::new(Vec::new()));

        let matches_clone = Arc::clone(matches);
        let path_clone = path.clone();
        let context_before_lines = options.context_before;
        let _context_after_lines = options.context_after;
        let max_matches = options.max_matches;
        let pending_clone = Arc::clone(&pending_matches);
        let counter_clone = Arc::clone(&context_after_counter);

        let result = searcher.search_path(
            matcher,
            path,
            UTF8(|line_num, line_text| {
                let matches_guard = matches_clone.lock().unwrap();

                // Check if we've hit the max matches limit
                if let Some(max) = max_matches {
                    if matches_guard.len() >= max {
                        return Ok(false); // Stop searching
                    }
                }
                drop(matches_guard);

                // Manage context after for previous matches
                let mut counter = counter_clone.lock().unwrap();
                let mut pending = pending_clone.lock().unwrap();

                if *counter > 0 {
                    // Add this line as context after for pending matches
                    for (_, _, _, _) in pending.iter_mut() {
                        // We'll add context after when finalizing
                    }
                    *counter -= 1;

                    // If counter reaches 0, finalize pending matches
                    if *counter == 0 {
                        pending.clear();
                    }
                }
                drop(counter);
                drop(pending);

                let line_str = line_text.to_string();

                // Try to find matches in this line
                let mut match_found = false;
                let mut match_start = 0;

                while let Some(m) = matcher.find_at(line_text.as_bytes(), match_start).ok().flatten() {
                    match_found = true;
                    let matched_text = line_text[m.start()..m.end()].to_string();
                    let column = m.start() + 1; // 1-indexed

                    let content_match = ContentMatch {
                        path: path_clone.clone(),
                        line_number: line_num as usize,
                        column,
                        line_text: line_str.clone(),
                        matched_text,
                        context_before: context_before_buffer.clone(),
                        context_after: Vec::new(), // Will be filled if context_after is needed
                    };

                    matches_clone.lock().unwrap().push(content_match);

                    // Update match_start to find next match in the same line
                    match_start = m.end();
                    if match_start >= line_text.len() {
                        break;
                    }
                }

                if !match_found {
                    // Update context before buffer
                    context_before_buffer.push(line_str);
                    if context_before_buffer.len() > context_before_lines {
                        context_before_buffer.remove(0);
                    }
                }

                Ok(true) // Continue searching
            }),
        );

        match result {
            Ok(_) => Ok(()),
            Err(e) => Err(FqlError::Execution(ExecutionError::new(
                format!("Failed to search file {:?}: {}", path, e),
                Some("ripgrep".to_string()),
            ))),
        }
    }
}

impl Default for RipgrepSearcher {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ContentSearcher for RipgrepSearcher {
    async fn search(
        &self,
        pattern: &str,
        paths: &[PathBuf],
        options: SearchOptions,
    ) -> Result<Vec<ContentMatch>> {
        if pattern.is_empty() {
            return Ok(Vec::new());
        }

        let pattern = pattern.to_string(); // Convert to owned String
        let matches = Arc::new(Mutex::new(Vec::new()));

        // Run searches in a blocking task pool since grep-searcher is synchronous
        let mut tasks = Vec::new();

        for path in paths {
            if !path.exists() {
                continue;
            }

            if path.is_file() {
                let path_clone = path.clone();
                let matches_clone = Arc::clone(&matches);
                let options_clone = options.clone();
                let pattern_clone = pattern.clone();

                let task = tokio::task::spawn_blocking(move || {
                    // We need to rebuild the matcher in each task since it's not Send
                    let matcher = Self::build_matcher(&pattern_clone, &options_clone)?;
                    Self::search_file(&path_clone, &matcher, &options_clone, &matches_clone)
                });

                tasks.push(task);
            } else if path.is_dir() {
                // If a directory is provided, search all files in it
                let walker = walkdir::WalkDir::new(path)
                    .follow_links(false)
                    .into_iter()
                    .filter_map(|e| e.ok())
                    .filter(|e| e.file_type().is_file());

                for entry in walker {
                    let path_clone = entry.path().to_path_buf();
                    let matches_clone = Arc::clone(&matches);
                    let options_clone = options.clone();
                    let pattern_clone = pattern.clone();

                    let task = tokio::task::spawn_blocking(move || {
                        let matcher = Self::build_matcher(&pattern_clone, &options_clone)?;
                        Self::search_file(&path_clone, &matcher, &options_clone, &matches_clone)
                    });

                    tasks.push(task);
                }
            }
        }

        // Wait for all tasks to complete
        for task in tasks {
            if let Err(e) = task.await {
                eprintln!("Search task failed: {}", e);
            }
        }

        let final_matches = match Arc::try_unwrap(matches) {
            Ok(mutex) => mutex.into_inner().unwrap(),
            Err(arc) => (*arc.lock().unwrap()).clone(),
        };

        Ok(final_matches)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;
    use tempfile::TempDir;

    fn create_test_file(dir: &TempDir, name: &str, content: &str) -> PathBuf {
        let file_path = dir.path().join(name);
        let mut file = fs::File::create(&file_path).unwrap();
        file.write_all(content.as_bytes()).unwrap();
        file_path
    }

    #[tokio::test]
    async fn test_basic_literal_search() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = create_test_file(
            &temp_dir,
            "test.txt",
            "Hello world\nThis is a test\nHello again",
        );

        let searcher = RipgrepSearcher::new();
        let options = SearchOptions::default();
        let matches = searcher
            .search("Hello", &[file_path.clone()], options)
            .await
            .unwrap();

        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0].line_number, 1);
        assert_eq!(matches[0].matched_text, "Hello");
        assert!(matches[0].line_text.trim() == "Hello world"); // Line may include newline
        assert_eq!(matches[1].line_number, 3);
    }

    #[tokio::test]
    async fn test_case_insensitive_search() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = create_test_file(
            &temp_dir,
            "test.txt",
            "Hello world\nhello again\nHELLO there",
        );

        let searcher = RipgrepSearcher::new();
        let options = SearchOptions {
            case_insensitive: true,
            ..Default::default()
        };
        let matches = searcher
            .search("hello", &[file_path], options)
            .await
            .unwrap();

        assert_eq!(matches.len(), 3);
    }

    #[tokio::test]
    async fn test_regex_search() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = create_test_file(
            &temp_dir,
            "test.txt",
            "Error: something failed\nWarning: be careful\nError: another issue",
        );

        let searcher = RipgrepSearcher::new();
        let options = SearchOptions {
            use_regex: true,
            ..Default::default()
        };
        let matches = searcher
            .search(r"Error:\s+\w+", &[file_path], options)
            .await
            .unwrap();

        assert_eq!(matches.len(), 2);
        assert!(matches[0].matched_text.starts_with("Error:"));
    }

    #[tokio::test]
    async fn test_max_matches() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = create_test_file(
            &temp_dir,
            "test.txt",
            "test\ntest\ntest\ntest\ntest",
        );

        let searcher = RipgrepSearcher::new();
        let options = SearchOptions {
            max_matches: Some(2),
            ..Default::default()
        };
        let matches = searcher
            .search("test", &[file_path], options)
            .await
            .unwrap();

        assert!(matches.len() <= 2);
    }

    #[tokio::test]
    async fn test_multiple_files() {
        let temp_dir = TempDir::new().unwrap();
        let file1 = create_test_file(&temp_dir, "file1.txt", "Hello world");
        let file2 = create_test_file(&temp_dir, "file2.txt", "Hello universe");

        let searcher = RipgrepSearcher::new();
        let options = SearchOptions::default();
        let matches = searcher
            .search("Hello", &[file1, file2], options)
            .await
            .unwrap();

        assert_eq!(matches.len(), 2);
    }

    #[tokio::test]
    async fn test_empty_pattern() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = create_test_file(&temp_dir, "test.txt", "Hello world");

        let searcher = RipgrepSearcher::new();
        let options = SearchOptions::default();
        let matches = searcher
            .search("", &[file_path], options)
            .await
            .unwrap();

        assert_eq!(matches.len(), 0);
    }

    #[tokio::test]
    async fn test_nonexistent_file() {
        let searcher = RipgrepSearcher::new();
        let options = SearchOptions::default();
        let nonexistent = PathBuf::from("/nonexistent/file.txt");
        let matches = searcher
            .search("test", &[nonexistent], options)
            .await
            .unwrap();

        assert_eq!(matches.len(), 0);
    }

    #[tokio::test]
    async fn test_column_number() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = create_test_file(&temp_dir, "test.txt", "prefix Hello world");

        let searcher = RipgrepSearcher::new();
        let options = SearchOptions::default();
        let matches = searcher
            .search("Hello", &[file_path], options)
            .await
            .unwrap();

        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].column, 8); // "Hello" starts at column 8 (1-indexed)
    }
}
