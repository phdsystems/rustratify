//! File scanning with gitignore support

use crate::classifier::{classify_test_file, detect_language, is_test_file};
use crate::detector::MockDetector;
use crate::types::{FileCounts, MockViolation, ScanResult, TestType};
use ignore::WalkBuilder;
use std::fs;
use std::path::Path;

/// Configuration for scanning
#[derive(Debug, Clone)]
pub struct ScanConfig {
    /// Whether to respect .gitignore files
    pub respect_gitignore: bool,
    /// Whether to include hidden files
    pub include_hidden: bool,
    /// Maximum depth to traverse (None = unlimited)
    pub max_depth: Option<usize>,
}

impl Default for ScanConfig {
    fn default() -> Self {
        Self {
            respect_gitignore: true,
            include_hidden: false,
            max_depth: None,
        }
    }
}

/// Scanner for finding and analyzing test files
pub struct Scanner {
    detector: MockDetector,
    config: ScanConfig,
}

impl Scanner {
    /// Create a new scanner with default configuration
    pub fn new() -> Self {
        Self {
            detector: MockDetector::new(),
            config: ScanConfig::default(),
        }
    }

    /// Create a scanner with custom configuration
    pub fn with_config(config: ScanConfig) -> Self {
        Self {
            detector: MockDetector::new(),
            config,
        }
    }

    /// Scan a directory for mock violations in test files
    pub fn scan(&self, root: &Path) -> ScanResult {
        let mut result = ScanResult::new(root.to_path_buf());

        let mut walker = WalkBuilder::new(root);
        walker
            .git_ignore(self.config.respect_gitignore)
            .hidden(!self.config.include_hidden)
            .ignore(self.config.respect_gitignore);

        if let Some(depth) = self.config.max_depth {
            walker.max_depth(Some(depth));
        }

        for entry in walker.build().filter_map(Result::ok) {
            let path = entry.path();

            // Skip directories
            if path.is_dir() {
                continue;
            }

            // Check if it's a test file
            if !is_test_file(path) {
                continue;
            }

            // Classify the test file
            let test_type = classify_test_file(path);
            result.file_counts.increment(test_type);

            // Skip files where mocks are allowed
            if test_type.mocks_allowed() {
                continue;
            }

            // Detect language
            let Some(language) = detect_language(path) else {
                continue;
            };

            // Read file content
            let Ok(content) = fs::read_to_string(path) else {
                continue;
            };

            // Detect violations
            let violations = self.detector.detect_in_file(path, &content, test_type, language);
            result.violations.extend(violations);
        }

        result
    }

    /// Scan a single file for violations
    pub fn scan_file(&self, path: &Path) -> Vec<MockViolation> {
        if !is_test_file(path) {
            return Vec::new();
        }

        let test_type = classify_test_file(path);
        if test_type.mocks_allowed() {
            return Vec::new();
        }

        let Some(language) = detect_language(path) else {
            return Vec::new();
        };

        let Ok(content) = fs::read_to_string(path) else {
            return Vec::new();
        };

        self.detector.detect_in_file(path, &content, test_type, language)
    }

    /// List all test files in a directory
    pub fn list_test_files(&self, root: &Path) -> Vec<(std::path::PathBuf, TestType)> {
        let mut files = Vec::new();

        let mut walker = WalkBuilder::new(root);
        walker
            .git_ignore(self.config.respect_gitignore)
            .hidden(!self.config.include_hidden)
            .ignore(self.config.respect_gitignore);

        if let Some(depth) = self.config.max_depth {
            walker.max_depth(Some(depth));
        }

        for entry in walker.build().filter_map(Result::ok) {
            let path = entry.path();

            if path.is_dir() {
                continue;
            }

            if is_test_file(path) {
                let test_type = classify_test_file(path);
                files.push((path.to_path_buf(), test_type));
            }
        }

        files
    }

    /// Get file counts by test type
    pub fn count_test_files(&self, root: &Path) -> FileCounts {
        let mut counts = FileCounts::default();

        let mut walker = WalkBuilder::new(root);
        walker
            .git_ignore(self.config.respect_gitignore)
            .hidden(!self.config.include_hidden)
            .ignore(self.config.respect_gitignore);

        if let Some(depth) = self.config.max_depth {
            walker.max_depth(Some(depth));
        }

        for entry in walker.build().filter_map(Result::ok) {
            let path = entry.path();

            if path.is_dir() {
                continue;
            }

            if is_test_file(path) {
                let test_type = classify_test_file(path);
                counts.increment(test_type);
            }
        }

        counts
    }
}

impl Default for Scanner {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn create_test_file(dir: &Path, name: &str, content: &str) {
        let path = dir.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }

    #[test]
    fn test_scan_finds_violations() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();

        // Create an integration test with mock usage
        create_test_file(
            root,
            "api_integration.rs",
            r#"
use mockall::{mock, predicate::*};

mock! {
    pub Service {}
}

#[test]
fn test_api() {
    let mock = MockService::new();
}
"#,
        );

        // Create a unit test (should be ignored)
        create_test_file(
            root,
            "helper_unit.rs",
            r#"
use mockall::{mock, predicate::*};

#[test]
fn test_helper() {}
"#,
        );

        let scanner = Scanner::new();
        let result = scanner.scan(root);

        // Should find violations only in integration test
        assert!(result.has_violations());
        assert!(result.violations.iter().all(|v| v.test_type == TestType::Integration));
    }

    #[test]
    fn test_scan_integration_directory() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();

        // Create tests/integration/ directory
        create_test_file(
            root,
            "tests/integration/database.rs",
            r#"
use mockall::mock;

#[test]
fn test_db() {}
"#,
        );

        let scanner = Scanner::new();
        let result = scanner.scan(root);

        assert!(result.has_violations());
        assert_eq!(result.file_counts.integration, 1);
    }

    #[test]
    fn test_list_test_files() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();

        create_test_file(root, "tests/foo_unit.rs", "");
        create_test_file(root, "tests/bar_integration.rs", "");
        create_test_file(root, "src/lib.rs", ""); // Not a test file

        let scanner = Scanner::new();
        let files = scanner.list_test_files(root);

        assert_eq!(files.len(), 2);
    }

    #[test]
    fn test_respects_gitignore() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();

        // Initialize git repo (required for ignore crate to honor .gitignore)
        std::process::Command::new("git")
            .args(["init"])
            .current_dir(root)
            .output()
            .expect("Failed to init git repo");

        // Create .gitignore
        fs::write(root.join(".gitignore"), "ignored/\n").unwrap();

        // Create test file in ignored directory
        create_test_file(root, "ignored/test_integration.rs", "use mockall::mock;");

        // Create test file in non-ignored directory
        create_test_file(root, "tests/api_integration.rs", "use mockall::mock;");

        let scanner = Scanner::new();
        let result = scanner.scan(root);

        // Should only find violations in non-ignored file
        assert_eq!(result.violation_count(), 1);
    }
}
