//! Integration tests for swe-testspy

use swe_testspy::{classify_test_file, ScanConfig, Scanner, TestType};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn create_test_file(dir: &Path, name: &str, content: &str) {
    let path = dir.join(name);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, content).unwrap();
}

/// Test that integration tests with mockall imports are detected
#[test]
fn test_detect_mockall_in_integration() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();

    create_test_file(
        root,
        "api_integration.rs",
        r#"
use mockall::{mock, predicate::*};

mock! {
    pub Database {}
    impl Database {
        fn get(&self, id: &str) -> Option<String>;
    }
}

#[test]
fn test_api() {
    let mock = MockDatabase::new();
    mock.expect_get().returning(|_| Some("test".to_string()));
}
"#,
    );

    let scanner = Scanner::new();
    let result = scanner.scan(root);

    assert!(result.has_violations(), "Should find violations");
    assert!(result.violation_count() >= 3, "Should find import, macro, and instantiation");

    // All violations should be in integration test
    for v in &result.violations {
        assert_eq!(v.test_type, TestType::Integration);
    }
}

/// Test that unit tests with mocks are NOT violations
#[test]
fn test_allow_mocks_in_unit() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();

    create_test_file(
        root,
        "service_unit.rs",
        r#"
use mockall::{mock, predicate::*};

mock! {
    pub Service {}
}

#[test]
fn test_service() {
    let mock = MockService::new();
}
"#,
    );

    let scanner = Scanner::new();
    let result = scanner.scan(root);

    assert!(!result.has_violations(), "Unit tests should allow mocks");
    assert_eq!(result.file_counts.unit, 1);
}

/// Test that e2e tests with mocks are NOT violations
#[test]
fn test_allow_mocks_in_e2e() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();

    create_test_file(
        root,
        "checkout_e2e.rs",
        r#"
use mockall::mock;

#[test]
fn test_checkout() {}
"#,
    );

    let scanner = Scanner::new();
    let result = scanner.scan(root);

    assert!(!result.has_violations(), "E2E tests should allow mocks/fixtures");
    assert_eq!(result.file_counts.e2e, 1);
}

/// Test that contract tests with mocks ARE violations
#[test]
fn test_detect_mocks_in_contract() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();

    create_test_file(
        root,
        "api_contracts.rs",
        r#"
use mockall::mock;

#[test]
fn test_contract() {}
"#,
    );

    let scanner = Scanner::new();
    let result = scanner.scan(root);

    assert!(result.has_violations(), "Contract tests should not use mocks");
    assert_eq!(result.file_counts.contract, 1);
}

/// Test directory-based classification
#[test]
fn test_integration_directory_detection() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();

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
    assert_eq!(result.violations[0].test_type, TestType::Integration);
}

/// Test TypeScript mock detection
#[test]
fn test_detect_typescript_mocks() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();

    create_test_file(
        root,
        "api.integration.ts",
        r#"
import { describe, test, mock } from 'bun:test';

mock.module('@tauri-apps/api/core', () => ({
    invoke: () => Promise.resolve({}),
}));

describe('API', () => {
    test('should work', () => {});
});
"#,
    );

    let scanner = Scanner::new();
    let result = scanner.scan(root);

    assert!(result.has_violations(), "Should detect TS mocks in integration");
    assert!(result.violations.iter().any(|v| v.code_snippet.contains("mock")));
}

/// Test gitignore respect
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

    // Create test in ignored directory
    create_test_file(
        root,
        "ignored/test_integration.rs",
        "use mockall::mock;",
    );

    // Create test in non-ignored directory
    create_test_file(
        root,
        "tests/api_integration.rs",
        "use mockall::mock;",
    );

    let scanner = Scanner::new();
    let result = scanner.scan(root);

    // Should only find one violation (not the ignored file)
    assert_eq!(result.violation_count(), 1);
}

/// Test hidden file exclusion
#[test]
fn test_excludes_hidden_by_default() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();

    // Create hidden directory with test
    create_test_file(
        root,
        ".hidden/test_integration.rs",
        "use mockall::mock;",
    );

    let scanner = Scanner::new();
    let result = scanner.scan(root);

    assert!(!result.has_violations(), "Hidden files should be excluded by default");
}

/// Test hidden file inclusion
#[test]
fn test_includes_hidden_when_configured() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();

    // Create hidden directory with test
    create_test_file(
        root,
        ".hidden/test_integration.rs",
        "use mockall::mock;",
    );

    let config = ScanConfig {
        include_hidden: true,
        respect_gitignore: true,
        max_depth: None,
    };
    let scanner = Scanner::with_config(config);
    let result = scanner.scan(root);

    assert!(result.has_violations(), "Hidden files should be included when configured");
}

/// Test file listing by type
#[test]
fn test_list_test_files() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();

    create_test_file(root, "tests/a_unit.rs", "");
    create_test_file(root, "tests/b_integration.rs", "");
    create_test_file(root, "tests/c_e2e.rs", "");
    create_test_file(root, "src/lib.rs", ""); // Not a test

    let scanner = Scanner::new();
    let files = scanner.list_test_files(root);

    assert_eq!(files.len(), 3);

    let unit_count = files.iter().filter(|(_, t)| *t == TestType::Unit).count();
    let int_count = files.iter().filter(|(_, t)| *t == TestType::Integration).count();
    let e2e_count = files.iter().filter(|(_, t)| *t == TestType::E2e).count();

    assert_eq!(unit_count, 1);
    assert_eq!(int_count, 1);
    assert_eq!(e2e_count, 1);
}

/// Test file count statistics
#[test]
fn test_count_test_files() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();

    create_test_file(root, "tests/a_unit.rs", "");
    create_test_file(root, "tests/b_unit.rs", "");
    create_test_file(root, "tests/c_integration.rs", "");

    let scanner = Scanner::new();
    let counts = scanner.count_test_files(root);

    assert_eq!(counts.unit, 2);
    assert_eq!(counts.integration, 1);
    assert_eq!(counts.total(), 3);
}

/// Test classification by file name patterns
#[test]
fn test_classification_patterns() {
    use std::path::PathBuf;

    // Unit patterns
    assert_eq!(classify_test_file(&PathBuf::from("foo_unit.rs")), TestType::Unit);
    assert_eq!(classify_test_file(&PathBuf::from("foo.unit.ts")), TestType::Unit);

    // Integration patterns
    assert_eq!(classify_test_file(&PathBuf::from("foo_integration.rs")), TestType::Integration);
    assert_eq!(classify_test_file(&PathBuf::from("foo.integration.ts")), TestType::Integration);

    // E2E patterns
    assert_eq!(classify_test_file(&PathBuf::from("foo_e2e.rs")), TestType::E2e);
    assert_eq!(classify_test_file(&PathBuf::from("foo.e2e.ts")), TestType::E2e);

    // Contract patterns
    assert_eq!(classify_test_file(&PathBuf::from("foo_contracts.rs")), TestType::Contract);
    assert_eq!(classify_test_file(&PathBuf::from("foo_contract.rs")), TestType::Contract);

    // Directory-based
    assert_eq!(classify_test_file(&PathBuf::from("tests/integration/foo.rs")), TestType::Integration);
    assert_eq!(classify_test_file(&PathBuf::from("tests/e2e/foo.rs")), TestType::E2e);

    // Unknown
    assert_eq!(classify_test_file(&PathBuf::from("tests/foo.rs")), TestType::Unknown);
}

/// Test mixed codebase with multiple test types
#[test]
fn test_mixed_codebase() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();

    // Unit tests with mocks (allowed)
    create_test_file(root, "tests/service_unit.rs", "use mockall::mock;");

    // Integration tests with mocks (violation)
    create_test_file(root, "tests/db_integration.rs", "use mockall::mock;");

    // E2E tests with mocks (allowed)
    create_test_file(root, "tests/flow_e2e.rs", "use mockall::mock;");

    // Contract tests with mocks (violation)
    create_test_file(root, "tests/api_contracts.rs", "use mockall::mock;");

    // Clean integration test (no violation)
    create_test_file(root, "tests/clean_integration.rs", "fn test() {}");

    let scanner = Scanner::new();
    let result = scanner.scan(root);

    // Should find violations only in integration and contract
    assert_eq!(result.violation_count(), 2);

    let types: Vec<_> = result.violations.iter().map(|v| v.test_type).collect();
    assert!(types.contains(&TestType::Integration));
    assert!(types.contains(&TestType::Contract));

    // File counts
    assert_eq!(result.file_counts.unit, 1);
    assert_eq!(result.file_counts.integration, 2); // db_integration + clean_integration
    assert_eq!(result.file_counts.e2e, 1);
    assert_eq!(result.file_counts.contract, 1);
}
