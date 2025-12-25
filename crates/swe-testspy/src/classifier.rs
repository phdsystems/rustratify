//! Test file classification based on naming conventions and location

use crate::types::{Language, TestType};
use std::path::Path;

/// Classify a test file by its path and name
pub fn classify_test_file(path: &Path) -> TestType {
    let path_str = path.to_string_lossy();
    let file_name = path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("");
    let stem = path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");

    // Check file naming conventions first (most specific)
    if stem.ends_with("_unit") || stem.ends_with(".unit") {
        return TestType::Unit;
    }

    if stem.ends_with("_integration") || stem.ends_with(".integration") {
        return TestType::Integration;
    }

    if stem.ends_with("_e2e") || stem.ends_with(".e2e") {
        return TestType::E2e;
    }

    if stem.ends_with("_contract") || stem.ends_with("_contracts")
        || stem.ends_with(".contract") || stem.ends_with(".contracts") {
        return TestType::Contract;
    }

    // Check directory location (handle both relative and absolute paths)
    if path_str.contains("/tests/integration/")
        || path_str.contains("\\tests\\integration\\")
        || path_str.starts_with("tests/integration/")
        || path_str.starts_with("tests\\integration\\") {
        return TestType::Integration;
    }

    if path_str.contains("/tests/e2e/")
        || path_str.contains("\\tests\\e2e\\")
        || path_str.starts_with("tests/e2e/")
        || path_str.starts_with("tests\\e2e\\") {
        return TestType::E2e;
    }

    if path_str.contains("/tests/contract/")
        || path_str.contains("\\tests\\contract\\")
        || path_str.contains("/tests/contracts/")
        || path_str.contains("\\tests\\contracts\\")
        || path_str.starts_with("tests/contract/")
        || path_str.starts_with("tests\\contract\\")
        || path_str.starts_with("tests/contracts/")
        || path_str.starts_with("tests\\contracts\\") {
        return TestType::Contract;
    }

    // Files in tests/unit/ directory
    if path_str.contains("/tests/unit/")
        || path_str.contains("\\tests\\unit\\")
        || path_str.starts_with("tests/unit/")
        || path_str.starts_with("tests\\unit\\") {
        return TestType::Unit;
    }

    // Inline tests in src/ are typically unit tests
    if (path_str.contains("/src/") || path_str.contains("\\src\\")
        || path_str.starts_with("src/") || path_str.starts_with("src\\"))
        && (file_name.ends_with("_test.rs") || file_name.ends_with(".test.ts") || file_name.ends_with(".test.js")) {
        return TestType::Unit;
    }

    // TypeScript/JavaScript specific patterns
    if file_name.ends_with(".spec.ts") || file_name.ends_with(".spec.js") {
        // Specs are typically unit tests unless in integration folder
        return TestType::Unit;
    }

    TestType::Unknown
}

/// Detect the language of a file
pub fn detect_language(path: &Path) -> Option<Language> {
    path.extension()
        .and_then(|ext| ext.to_str())
        .and_then(Language::from_extension)
}

/// Check if a file is a test file based on extension and name patterns
pub fn is_test_file(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };

    // Must be a supported language
    if !matches!(ext, "rs" | "ts" | "tsx" | "js" | "jsx") {
        return false;
    }

    let file_name = path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("");
    let path_str = path.to_string_lossy();

    // Rust test patterns
    if ext == "rs" {
        // Files in tests/ directory (handle both relative and absolute paths)
        if path_str.contains("/tests/") || path_str.contains("\\tests\\")
            || path_str.starts_with("tests/") || path_str.starts_with("tests\\") {
            return true;
        }
        // Files ending in _test.rs
        if file_name.ends_with("_test.rs") {
            return true;
        }
        // Files with test suffix patterns
        if file_name.ends_with("_unit.rs")
            || file_name.ends_with("_integration.rs")
            || file_name.ends_with("_e2e.rs")
            || file_name.ends_with("_contract.rs")
            || file_name.ends_with("_contracts.rs") {
            return true;
        }
    }

    // TypeScript/JavaScript test patterns
    if matches!(ext, "ts" | "tsx" | "js" | "jsx") {
        // Common patterns: .test., .spec., .unit., .integration., .e2e.
        if file_name.contains(".test.") || file_name.contains(".spec.")
            || file_name.contains(".unit.") || file_name.contains(".integration.")
            || file_name.contains(".e2e.") || file_name.contains(".contract.") {
            return true;
        }
        // Underscore patterns
        if file_name.ends_with("_test.ts")
            || file_name.ends_with("_test.js")
            || file_name.ends_with("_unit.ts")
            || file_name.ends_with("_unit.js")
            || file_name.ends_with("_integration.ts")
            || file_name.ends_with("_integration.js")
            || file_name.ends_with("_e2e.ts")
            || file_name.ends_with("_e2e.js") {
            return true;
        }
        // Files in __tests__ directory
        if path_str.contains("/__tests__/") || path_str.contains("\\__tests__\\") {
            return true;
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_classify_unit_test() {
        assert_eq!(
            classify_test_file(&PathBuf::from("src/service_unit.rs")),
            TestType::Unit
        );
        assert_eq!(
            classify_test_file(&PathBuf::from("tests/auth.unit.ts")),
            TestType::Unit
        );
    }

    #[test]
    fn test_classify_integration_test() {
        assert_eq!(
            classify_test_file(&PathBuf::from("tests/api_integration.rs")),
            TestType::Integration
        );
        assert_eq!(
            classify_test_file(&PathBuf::from("tests/integration/database.rs")),
            TestType::Integration
        );
    }

    #[test]
    fn test_classify_e2e_test() {
        assert_eq!(
            classify_test_file(&PathBuf::from("tests/login_e2e.rs")),
            TestType::E2e
        );
        assert_eq!(
            classify_test_file(&PathBuf::from("tests/e2e/checkout.ts")),
            TestType::E2e
        );
    }

    #[test]
    fn test_classify_contract_test() {
        assert_eq!(
            classify_test_file(&PathBuf::from("tests/api_contracts.rs")),
            TestType::Contract
        );
    }

    #[test]
    fn test_classify_inline_test() {
        assert_eq!(
            classify_test_file(&PathBuf::from("src/utils/helper_test.rs")),
            TestType::Unit
        );
    }

    #[test]
    fn test_is_test_file() {
        assert!(is_test_file(&PathBuf::from("tests/foo.rs")));
        assert!(is_test_file(&PathBuf::from("src/bar_test.rs")));
        assert!(is_test_file(&PathBuf::from("src/baz.test.ts")));
        assert!(is_test_file(&PathBuf::from("src/qux.spec.js")));
        assert!(!is_test_file(&PathBuf::from("src/lib.rs")));
        assert!(!is_test_file(&PathBuf::from("src/main.ts")));
    }

    #[test]
    fn test_detect_language() {
        assert_eq!(detect_language(&PathBuf::from("foo.rs")), Some(Language::Rust));
        assert_eq!(detect_language(&PathBuf::from("bar.ts")), Some(Language::TypeScript));
        assert_eq!(detect_language(&PathBuf::from("baz.js")), Some(Language::JavaScript));
        assert_eq!(detect_language(&PathBuf::from("qux.py")), None);
    }
}
