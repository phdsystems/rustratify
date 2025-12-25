//! Core types for swe-testspy

use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;

/// Test category based on naming conventions and location
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TestType {
    /// Unit tests - mocks ALLOWED
    /// Patterns: *_unit.rs, src/**/*_test.rs (inline)
    Unit,

    /// Integration tests - mocks PROHIBITED
    /// Patterns: *_integration.rs, tests/integration/*.rs
    Integration,

    /// End-to-end tests - fixtures allowed
    /// Patterns: *_e2e.rs, tests/e2e/*.rs
    E2e,

    /// Contract tests - type validation only
    /// Patterns: *_contracts.rs, *_contracts.ts
    Contract,

    /// Unknown test type
    Unknown,
}

impl TestType {
    /// Whether mocks are allowed for this test type
    pub fn mocks_allowed(&self) -> bool {
        matches!(self, TestType::Unit | TestType::E2e | TestType::Unknown)
    }

    /// Human-readable name
    pub fn name(&self) -> &'static str {
        match self {
            TestType::Unit => "unit",
            TestType::Integration => "integration",
            TestType::E2e => "e2e",
            TestType::Contract => "contract",
            TestType::Unknown => "unknown",
        }
    }
}

impl fmt::Display for TestType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// Type of mock pattern detected
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MockPatternType {
    /// Import statement (use mockall::*, import { mock })
    Import,
    /// Macro invocation (mock!{})
    MacroInvocation,
    /// Mock instantiation (MockService::new())
    Instantiation,
    /// Expect call (.expect_*())
    ExpectCall,
}

impl MockPatternType {
    /// Human-readable name
    pub fn name(&self) -> &'static str {
        match self {
            MockPatternType::Import => "import",
            MockPatternType::MacroInvocation => "macro",
            MockPatternType::Instantiation => "instantiation",
            MockPatternType::ExpectCall => "expect_call",
        }
    }

    /// Description for error messages
    pub fn description(&self) -> &'static str {
        match self {
            MockPatternType::Import => "mock library import",
            MockPatternType::MacroInvocation => "mock! macro invocation",
            MockPatternType::Instantiation => "Mock* instantiation",
            MockPatternType::ExpectCall => ".expect_*() call",
        }
    }
}

impl fmt::Display for MockPatternType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// A detected mock violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MockViolation {
    /// Path to the file containing the violation
    pub file_path: PathBuf,
    /// Type of test file
    pub test_type: TestType,
    /// Line number (1-indexed)
    pub line: usize,
    /// Column number (1-indexed)
    pub column: usize,
    /// Type of mock pattern found
    pub pattern_type: MockPatternType,
    /// Code snippet showing the violation
    pub code_snippet: String,
    /// Human-readable message
    pub message: String,
}

impl MockViolation {
    /// Create a new violation
    pub fn new(
        file_path: PathBuf,
        test_type: TestType,
        line: usize,
        column: usize,
        pattern_type: MockPatternType,
        code_snippet: String,
    ) -> Self {
        let message = format!(
            "{} in {} test",
            pattern_type.description(),
            test_type.name()
        );
        Self {
            file_path,
            test_type,
            line,
            column,
            pattern_type,
            code_snippet,
            message,
        }
    }

    /// Format as GitHub Actions annotation
    pub fn to_github_annotation(&self) -> String {
        format!(
            "::error file={},line={},col={}::{}",
            self.file_path.display(),
            self.line,
            self.column,
            self.message
        )
    }
}

/// Result of scanning a project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    /// Root path that was scanned
    pub root: PathBuf,
    /// All violations found
    pub violations: Vec<MockViolation>,
    /// Number of files scanned by type
    pub file_counts: FileCounts,
}

impl ScanResult {
    /// Create a new scan result
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            violations: Vec::new(),
            file_counts: FileCounts::default(),
        }
    }

    /// Whether any violations were found
    pub fn has_violations(&self) -> bool {
        !self.violations.is_empty()
    }

    /// Number of violations
    pub fn violation_count(&self) -> usize {
        self.violations.len()
    }
}

/// Count of test files by type
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FileCounts {
    pub unit: usize,
    pub integration: usize,
    pub e2e: usize,
    pub contract: usize,
    pub unknown: usize,
}

impl FileCounts {
    /// Total number of test files
    pub fn total(&self) -> usize {
        self.unit + self.integration + self.e2e + self.contract + self.unknown
    }

    /// Increment count for a test type
    pub fn increment(&mut self, test_type: TestType) {
        match test_type {
            TestType::Unit => self.unit += 1,
            TestType::Integration => self.integration += 1,
            TestType::E2e => self.e2e += 1,
            TestType::Contract => self.contract += 1,
            TestType::Unknown => self.unknown += 1,
        }
    }
}

/// Output format for scan results
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, clap::ValueEnum)]
pub enum OutputFormat {
    /// Colored terminal output
    #[default]
    Terminal,
    /// JSON output
    Json,
    /// GitHub Actions annotations
    Github,
}

/// Language of a test file
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    Rust,
    TypeScript,
    JavaScript,
}

impl Language {
    /// Detect language from file extension
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext {
            "rs" => Some(Language::Rust),
            "ts" | "tsx" => Some(Language::TypeScript),
            "js" | "jsx" => Some(Language::JavaScript),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_type_mocks_allowed() {
        assert!(TestType::Unit.mocks_allowed());
        assert!(!TestType::Integration.mocks_allowed());
        assert!(TestType::E2e.mocks_allowed());
        assert!(!TestType::Contract.mocks_allowed());
    }

    #[test]
    fn test_violation_github_annotation() {
        let violation = MockViolation::new(
            PathBuf::from("tests/foo_integration.rs"),
            TestType::Integration,
            10,
            1,
            MockPatternType::Import,
            "use mockall::*;".to_string(),
        );
        let annotation = violation.to_github_annotation();
        assert!(annotation.starts_with("::error"));
        assert!(annotation.contains("line=10"));
    }

    #[test]
    fn test_file_counts() {
        let mut counts = FileCounts::default();
        counts.increment(TestType::Unit);
        counts.increment(TestType::Integration);
        counts.increment(TestType::Integration);
        assert_eq!(counts.total(), 3);
        assert_eq!(counts.unit, 1);
        assert_eq!(counts.integration, 2);
    }
}
