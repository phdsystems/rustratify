//! Path matching implementation using glob patterns
//!
//! This backend provides file path matching using glob patterns with support for:
//! - Standard glob patterns (*, **, ?, [])
//! - .gitignore file respect
//! - Sorted results

use async_trait::async_trait;
use fql_common::{ExecutionError, FqlError, Result};
use fql_spi::PathMatcher;
use globset::Glob;
use ignore::WalkBuilder;
use std::path::{Path, PathBuf};

/// Glob-based path matching backend
///
/// Provides file path matching using glob patterns while respecting .gitignore files.
///
/// # Examples
///
/// ```no_run
/// use fql_core::backends::glob::GlobMatcher;
/// use fql_spi::PathMatcher;
/// use std::path::Path;
///
/// #[tokio::main]
/// async fn main() {
///     let matcher = GlobMatcher::new();
///     let matches = matcher.match_glob("**/*.rs", Path::new(".")).await.unwrap();
///     println!("Found {} Rust files", matches.len());
/// }
/// ```
pub struct GlobMatcher {
    /// Configuration for respecting gitignore files
    respect_gitignore: bool,
    /// Whether to include hidden files
    include_hidden: bool,
}

impl GlobMatcher {
    /// Create a new glob matcher with default settings
    ///
    /// Defaults:
    /// - Respects .gitignore files
    /// - Excludes hidden files
    pub fn new() -> Self {
        Self {
            respect_gitignore: true,
            include_hidden: false,
        }
    }

    /// Create a glob matcher that respects .gitignore files
    pub fn with_gitignore(mut self, respect: bool) -> Self {
        self.respect_gitignore = respect;
        self
    }

    /// Create a glob matcher that includes hidden files
    pub fn with_hidden(mut self, include: bool) -> Self {
        self.include_hidden = include;
        self
    }
}

impl Default for GlobMatcher {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl PathMatcher for GlobMatcher {
    async fn match_glob(&self, pattern: &str, root: &Path) -> Result<Vec<PathBuf>> {
        // Parse the glob pattern
        let glob = Glob::new(pattern).map_err(|e| {
            FqlError::Execution(ExecutionError::new(
                format!("Invalid glob pattern '{}': {}", pattern, e),
                None,
            ))
        })?;
        let matcher = glob.compile_matcher();

        // Check if root directory exists
        if !root.exists() {
            return Ok(Vec::new());
        }

        // If root is not a directory, return empty result
        if !root.is_dir() {
            return Ok(Vec::new());
        }

        // Build the walker
        let mut builder = WalkBuilder::new(root);
        builder
            .git_ignore(self.respect_gitignore)
            .hidden(!self.include_hidden)
            .follow_links(false);

        // Collect matching paths in a blocking task to avoid blocking the async runtime
        let matches = tokio::task::spawn_blocking({
            let root = root.to_path_buf();
            move || {
                let mut results = Vec::new();

                for entry in builder.build() {
                    match entry {
                        Ok(entry) => {
                            let path = entry.path();

                            // Only match files, not directories
                            if !path.is_file() {
                                continue;
                            }

                            // Get relative path from root for matching
                            let relative_path = if let Ok(rel) = path.strip_prefix(&root) {
                                rel
                            } else {
                                path
                            };

                            // Check if the path matches the glob pattern
                            if matcher.is_match(relative_path) {
                                results.push(path.to_path_buf());
                            }
                        }
                        Err(e) => {
                            // Skip entries that error (e.g., permission denied)
                            eprintln!("Warning: Failed to read entry: {}", e);
                            continue;
                        }
                    }
                }

                // Sort results for consistent ordering
                results.sort();
                results
            }
        })
        .await
        .map_err(|e| {
            FqlError::Execution(ExecutionError::new(
                format!("Failed to execute glob matching: {}", e),
                None,
            ))
        })?;

        Ok(matches)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    /// Helper to create test files in a temporary directory
    fn create_test_files(files: &[&str]) -> TempDir {
        let temp_dir = TempDir::new().unwrap();

        for file_path in files {
            let full_path = temp_dir.path().join(file_path);

            // Create parent directories if needed
            if let Some(parent) = full_path.parent() {
                fs::create_dir_all(parent).unwrap();
            }

            // Create the file
            fs::write(&full_path, "test content").unwrap();
        }

        temp_dir
    }

    #[tokio::test]
    async fn test_simple_wildcard() {
        let temp_dir = create_test_files(&[
            "file1.txt",
            "file2.txt",
            "file3.rs",
        ]);

        let matcher = GlobMatcher::new();
        let matches = matcher.match_glob("*.txt", temp_dir.path()).await.unwrap();

        assert_eq!(matches.len(), 2);
        assert!(matches.iter().any(|p| p.file_name().unwrap() == "file1.txt"));
        assert!(matches.iter().any(|p| p.file_name().unwrap() == "file2.txt"));
    }

    #[tokio::test]
    async fn test_recursive_wildcard() {
        let temp_dir = create_test_files(&[
            "src/main.rs",
            "src/lib.rs",
            "src/utils/helper.rs",
            "tests/test.rs",
            "README.md",
        ]);

        let matcher = GlobMatcher::new();
        let matches = matcher.match_glob("**/*.rs", temp_dir.path()).await.unwrap();

        assert_eq!(matches.len(), 4);
    }

    #[tokio::test]
    async fn test_question_mark_pattern() {
        let temp_dir = create_test_files(&[
            "file1.txt",
            "file2.txt",
            "file10.txt",
        ]);

        let matcher = GlobMatcher::new();
        let matches = matcher.match_glob("file?.txt", temp_dir.path()).await.unwrap();

        assert_eq!(matches.len(), 2);
        assert!(matches.iter().any(|p| p.file_name().unwrap() == "file1.txt"));
        assert!(matches.iter().any(|p| p.file_name().unwrap() == "file2.txt"));
    }

    #[tokio::test]
    async fn test_bracket_pattern() {
        let temp_dir = create_test_files(&[
            "FileA.md",
            "FileB.md",
            "Filec.md",
            "README.md",
        ]);

        let matcher = GlobMatcher::new();
        let matches = matcher.match_glob("File[A-Z].md", temp_dir.path()).await.unwrap();

        assert_eq!(matches.len(), 2);
        assert!(matches.iter().any(|p| p.file_name().unwrap() == "FileA.md"));
        assert!(matches.iter().any(|p| p.file_name().unwrap() == "FileB.md"));
    }

    #[tokio::test]
    async fn test_nested_pattern() {
        let temp_dir = create_test_files(&[
            "src/controllers/user.ts",
            "src/controllers/auth.ts",
            "src/models/user.ts",
            "tests/user.ts",
        ]);

        let matcher = GlobMatcher::new();
        let matches = matcher.match_glob("src/**/*.ts", temp_dir.path()).await.unwrap();

        assert_eq!(matches.len(), 3);
    }

    #[tokio::test]
    async fn test_non_existent_directory() {
        let matcher = GlobMatcher::new();
        let matches = matcher.match_glob("*.txt", Path::new("/non/existent/path")).await.unwrap();

        assert_eq!(matches.len(), 0);
    }

    #[tokio::test]
    async fn test_sorted_results() {
        let temp_dir = create_test_files(&[
            "zebra.txt",
            "alpha.txt",
            "beta.txt",
        ]);

        let matcher = GlobMatcher::new();
        let matches = matcher.match_glob("*.txt", temp_dir.path()).await.unwrap();

        assert_eq!(matches.len(), 3);

        // Verify results are sorted
        let filenames: Vec<_> = matches.iter()
            .map(|p| p.file_name().unwrap().to_str().unwrap())
            .collect();

        assert_eq!(filenames[0], "alpha.txt");
        assert_eq!(filenames[1], "beta.txt");
        assert_eq!(filenames[2], "zebra.txt");
    }

    #[tokio::test]
    async fn test_gitignore_respect() {
        let temp_dir = create_test_files(&[
            "src/main.rs",
            "target/debug/output.txt",
            "node_modules/package/index.js",
        ]);

        // Create a .gitignore file
        let gitignore_path = temp_dir.path().join(".gitignore");
        fs::write(&gitignore_path, "target/\nnode_modules/\n").unwrap();

        // Initialize a git repo so .gitignore is respected
        std::process::Command::new("git")
            .args(&["init"])
            .current_dir(temp_dir.path())
            .output()
            .ok();

        let matcher = GlobMatcher::new().with_gitignore(true);
        let matches = matcher.match_glob("**/*", temp_dir.path()).await.unwrap();

        // Should not include files in target/ or node_modules/
        assert!(!matches.iter().any(|p| p.to_str().unwrap().contains("target")));
        assert!(!matches.iter().any(|p| p.to_str().unwrap().contains("node_modules")));
        assert!(matches.iter().any(|p| p.to_str().unwrap().contains("main.rs")));
    }

    #[tokio::test]
    async fn test_invalid_pattern() {
        let temp_dir = TempDir::new().unwrap();
        let matcher = GlobMatcher::new();

        // Invalid glob pattern with unclosed bracket
        let result = matcher.match_glob("[abc", temp_dir.path()).await;

        assert!(result.is_err());
        match result {
            Err(FqlError::Execution(_)) => (),
            _ => panic!("Expected ExecutionError for invalid pattern"),
        }
    }

    #[tokio::test]
    async fn test_hidden_files() {
        let temp_dir = create_test_files(&[
            "visible.txt",
            ".hidden.txt",
        ]);

        // Default: exclude hidden files
        let matcher = GlobMatcher::new();
        let matches = matcher.match_glob("*.txt", temp_dir.path()).await.unwrap();
        assert_eq!(matches.len(), 1);
        assert!(matches.iter().any(|p| p.file_name().unwrap() == "visible.txt"));

        // Include hidden files
        let matcher = GlobMatcher::new().with_hidden(true);
        let matches = matcher.match_glob("*.txt", temp_dir.path()).await.unwrap();
        assert_eq!(matches.len(), 2);
    }
}
