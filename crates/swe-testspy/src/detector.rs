//! Mock pattern detection for Rust and TypeScript/JavaScript

use crate::types::{Language, MockPatternType, MockViolation, TestType};
use regex::Regex;
use std::path::Path;

/// Detection result for a single line
#[derive(Debug)]
pub struct LineMatch {
    pub line_number: usize,
    pub column: usize,
    pub pattern_type: MockPatternType,
    pub snippet: String,
}

/// Detect mock patterns in source code
pub struct MockDetector {
    // Rust patterns
    rust_import: Regex,
    rust_macro: Regex,
    rust_instantiation: Regex,
    rust_expect: Regex,

    // TypeScript/JavaScript patterns
    ts_import_mock: Regex,
    ts_mock_call: Regex,
    ts_mock_module: Regex,
    ts_jest_mock: Regex,
    ts_vi_mock: Regex,
}

impl MockDetector {
    /// Create a new mock detector with compiled patterns
    pub fn new() -> Self {
        Self {
            // Rust: use mockall::* or use mockall::{mock, ...}
            rust_import: Regex::new(r"^\s*use\s+mockall(\s*::|;)").unwrap(),

            // Rust: mock! { ... }
            rust_macro: Regex::new(r"^\s*mock!\s*\{").unwrap(),

            // Rust: MockFoo::new() or let mock = MockService::default()
            rust_instantiation: Regex::new(r"Mock[A-Z][a-zA-Z0-9_]*::(new|default)\s*\(").unwrap(),

            // Rust: .expect_foo() calls
            rust_expect: Regex::new(r"\.expect_[a-z_]+\s*\(").unwrap(),

            // TS: import { mock } from 'bun:test'
            ts_import_mock: Regex::new(r#"import\s*\{[^}]*\bmock\b[^}]*\}\s*from\s*['"](bun:test|vitest|jest)['"]"#).unwrap(),

            // TS: mock(() => ...) or mock.fn()
            ts_mock_call: Regex::new(r"\bmock\s*\(\s*\(").unwrap(),

            // TS: mock.module('...') - bun specific
            ts_mock_module: Regex::new(r"\bmock\.module\s*\(").unwrap(),

            // TS: jest.mock('...')
            ts_jest_mock: Regex::new(r"\bjest\.mock\s*\(").unwrap(),

            // TS: vi.mock('...')
            ts_vi_mock: Regex::new(r"\bvi\.mock\s*\(").unwrap(),
        }
    }

    /// Detect all mock patterns in a file
    pub fn detect_in_file(
        &self,
        path: &Path,
        content: &str,
        test_type: TestType,
        language: Language,
    ) -> Vec<MockViolation> {
        let matches = match language {
            Language::Rust => self.detect_rust(content),
            Language::TypeScript | Language::JavaScript => self.detect_typescript(content),
        };

        matches
            .into_iter()
            .map(|m| {
                MockViolation::new(
                    path.to_path_buf(),
                    test_type,
                    m.line_number,
                    m.column,
                    m.pattern_type,
                    m.snippet,
                )
            })
            .collect()
    }

    /// Detect mock patterns in Rust code
    fn detect_rust(&self, content: &str) -> Vec<LineMatch> {
        let mut matches = Vec::new();

        for (line_idx, line) in content.lines().enumerate() {
            let line_number = line_idx + 1;

            // Check import pattern
            if let Some(m) = self.rust_import.find(line) {
                matches.push(LineMatch {
                    line_number,
                    column: m.start() + 1,
                    pattern_type: MockPatternType::Import,
                    snippet: line.trim().to_string(),
                });
            }

            // Check mock! macro
            if let Some(m) = self.rust_macro.find(line) {
                matches.push(LineMatch {
                    line_number,
                    column: m.start() + 1,
                    pattern_type: MockPatternType::MacroInvocation,
                    snippet: line.trim().to_string(),
                });
            }

            // Check Mock* instantiation
            if let Some(m) = self.rust_instantiation.find(line) {
                matches.push(LineMatch {
                    line_number,
                    column: m.start() + 1,
                    pattern_type: MockPatternType::Instantiation,
                    snippet: line.trim().to_string(),
                });
            }

            // Check .expect_*() calls
            if let Some(m) = self.rust_expect.find(line) {
                matches.push(LineMatch {
                    line_number,
                    column: m.start() + 1,
                    pattern_type: MockPatternType::ExpectCall,
                    snippet: line.trim().to_string(),
                });
            }
        }

        matches
    }

    /// Detect mock patterns in TypeScript/JavaScript code
    fn detect_typescript(&self, content: &str) -> Vec<LineMatch> {
        let mut matches = Vec::new();

        for (line_idx, line) in content.lines().enumerate() {
            let line_number = line_idx + 1;

            // Check mock import
            if let Some(m) = self.ts_import_mock.find(line) {
                matches.push(LineMatch {
                    line_number,
                    column: m.start() + 1,
                    pattern_type: MockPatternType::Import,
                    snippet: line.trim().to_string(),
                });
            }

            // Check mock() calls
            if let Some(m) = self.ts_mock_call.find(line) {
                matches.push(LineMatch {
                    line_number,
                    column: m.start() + 1,
                    pattern_type: MockPatternType::Instantiation,
                    snippet: line.trim().to_string(),
                });
            }

            // Check mock.module() calls
            if let Some(m) = self.ts_mock_module.find(line) {
                matches.push(LineMatch {
                    line_number,
                    column: m.start() + 1,
                    pattern_type: MockPatternType::MacroInvocation,
                    snippet: line.trim().to_string(),
                });
            }

            // Check jest.mock() calls
            if let Some(m) = self.ts_jest_mock.find(line) {
                matches.push(LineMatch {
                    line_number,
                    column: m.start() + 1,
                    pattern_type: MockPatternType::MacroInvocation,
                    snippet: line.trim().to_string(),
                });
            }

            // Check vi.mock() calls
            if let Some(m) = self.ts_vi_mock.find(line) {
                matches.push(LineMatch {
                    line_number,
                    column: m.start() + 1,
                    pattern_type: MockPatternType::MacroInvocation,
                    snippet: line.trim().to_string(),
                });
            }
        }

        matches
    }
}

impl Default for MockDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_detect_rust_import() {
        let detector = MockDetector::new();
        let content = r#"
use mockall::{mock, predicate::*};
use std::collections::HashMap;
"#;
        let matches = detector.detect_rust(content);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].pattern_type, MockPatternType::Import);
        assert_eq!(matches[0].line_number, 2);
    }

    #[test]
    fn test_detect_rust_macro() {
        let detector = MockDetector::new();
        let content = r#"
mock! {
    pub MyService {}
}
"#;
        let matches = detector.detect_rust(content);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].pattern_type, MockPatternType::MacroInvocation);
    }

    #[test]
    fn test_detect_rust_instantiation() {
        let detector = MockDetector::new();
        let content = r#"
let mock = MockService::new();
let other = MockRepository::default();
"#;
        let matches = detector.detect_rust(content);
        assert_eq!(matches.len(), 2);
        assert!(matches.iter().all(|m| m.pattern_type == MockPatternType::Instantiation));
    }

    #[test]
    fn test_detect_rust_expect() {
        let detector = MockDetector::new();
        let content = r#"
mock.expect_get().times(1).returning(|_| Ok(()));
mock.expect_save().once().returning(|_| Ok(()));
"#;
        let matches = detector.detect_rust(content);
        assert_eq!(matches.len(), 2);
        assert!(matches.iter().all(|m| m.pattern_type == MockPatternType::ExpectCall));
    }

    #[test]
    fn test_detect_typescript_import() {
        let detector = MockDetector::new();
        let content = r#"
import { describe, test, mock } from 'bun:test';
import { vi } from 'vitest';
"#;
        let matches = detector.detect_typescript(content);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].pattern_type, MockPatternType::Import);
    }

    #[test]
    fn test_detect_typescript_mock_module() {
        let detector = MockDetector::new();
        let content = r#"
mock.module('@tauri-apps/api/core', () => ({
    invoke: mockInvoke,
}));
"#;
        let matches = detector.detect_typescript(content);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].pattern_type, MockPatternType::MacroInvocation);
    }

    #[test]
    fn test_detect_jest_mock() {
        let detector = MockDetector::new();
        let content = r#"
jest.mock('./myModule', () => ({
    myFunction: jest.fn(),
}));
"#;
        let matches = detector.detect_typescript(content);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].pattern_type, MockPatternType::MacroInvocation);
    }

    #[test]
    fn test_detect_in_file() {
        let detector = MockDetector::new();
        let path = PathBuf::from("tests/foo_integration.rs");
        let content = r#"
use mockall::{mock, predicate::*};

mock! {
    pub Service {}
}
"#;
        let violations = detector.detect_in_file(
            &path,
            content,
            TestType::Integration,
            Language::Rust,
        );
        assert_eq!(violations.len(), 2);
        assert!(violations.iter().all(|v| v.test_type == TestType::Integration));
    }
}
