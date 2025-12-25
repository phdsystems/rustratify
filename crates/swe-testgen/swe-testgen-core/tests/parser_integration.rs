//! Integration tests for language parsers.
//!
//! These tests verify that parsers correctly extract functions and classes
//! from real source files.

use swe_testgen_core::MultiLanguageParser;

const FIXTURES_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

fn read_fixture(filename: &str) -> String {
    let path = format!("{}/{}", FIXTURES_DIR, filename);
    std::fs::read_to_string(&path).expect(&format!("Failed to read fixture: {}", path))
}

// =============================================================================
// TypeScript Parser Integration Tests
// =============================================================================

#[test]
#[cfg(feature = "typescript")]
fn test_typescript_parser_extracts_functions() {
    let parser = MultiLanguageParser::new();
    let source = read_fixture("sample.ts");

    let functions = parser
        .extract_functions_from_source(&source, "typescript")
        .expect("Failed to parse TypeScript");

    // Should find: add, subtract, fetchData
    assert!(functions.len() >= 3, "Expected at least 3 functions, got {}", functions.len());

    let function_names: Vec<&str> = functions.iter().map(|f| f.name.as_str()).collect();
    assert!(function_names.contains(&"add"), "Missing 'add' function");
    assert!(function_names.contains(&"subtract"), "Missing 'subtract' function");
    assert!(function_names.contains(&"fetchData"), "Missing 'fetchData' function");

    // Check fetchData is marked as async
    let fetch_fn = functions.iter().find(|f| f.name == "fetchData").unwrap();
    assert!(fetch_fn.is_async, "fetchData should be async");
}

#[test]
#[cfg(feature = "typescript")]
fn test_typescript_parser_extracts_classes() {
    let parser = MultiLanguageParser::new();
    let source = read_fixture("sample.ts");

    let classes = parser
        .extract_classes_from_source(&source, "typescript")
        .expect("Failed to parse TypeScript");

    // Should find: Calculator
    assert!(!classes.is_empty(), "Expected at least 1 class");

    let calculator = classes.iter().find(|c| c.name == "Calculator");
    assert!(calculator.is_some(), "Missing 'Calculator' class");

    let calc = calculator.unwrap();
    let method_names: Vec<&str> = calc.methods.iter().map(|m| m.name.as_str()).collect();

    assert!(method_names.contains(&"add"), "Calculator missing 'add' method");
    assert!(method_names.contains(&"getValue"), "Calculator missing 'getValue' method");
}

// =============================================================================
// Python Parser Integration Tests
// =============================================================================

#[test]
#[cfg(feature = "python")]
fn test_python_parser_extracts_functions() {
    let parser = MultiLanguageParser::new();
    let source = read_fixture("sample.py");

    let functions = parser
        .extract_functions_from_source(&source, "python")
        .expect("Failed to parse Python");

    // Should find: add, subtract, fetch_data
    assert!(functions.len() >= 3, "Expected at least 3 functions, got {}", functions.len());

    let function_names: Vec<&str> = functions.iter().map(|f| f.name.as_str()).collect();
    assert!(function_names.contains(&"add"), "Missing 'add' function");
    assert!(function_names.contains(&"subtract"), "Missing 'subtract' function");
    assert!(function_names.contains(&"fetch_data"), "Missing 'fetch_data' function");

    // Check fetch_data is marked as async
    let fetch_fn = functions.iter().find(|f| f.name == "fetch_data").unwrap();
    assert!(fetch_fn.is_async, "fetch_data should be async");
}

#[test]
#[cfg(feature = "python")]
fn test_python_parser_extracts_classes() {
    let parser = MultiLanguageParser::new();
    let source = read_fixture("sample.py");

    let classes = parser
        .extract_classes_from_source(&source, "python")
        .expect("Failed to parse Python");

    assert!(!classes.is_empty(), "Expected at least 1 class");

    let calculator = classes.iter().find(|c| c.name == "Calculator");
    assert!(calculator.is_some(), "Missing 'Calculator' class");

    let calc = calculator.unwrap();
    let method_names: Vec<&str> = calc.methods.iter().map(|m| m.name.as_str()).collect();

    assert!(method_names.contains(&"add"), "Calculator missing 'add' method");
    assert!(method_names.contains(&"get_value"), "Calculator missing 'get_value' method");
}

// =============================================================================
// Go Parser Integration Tests
// =============================================================================

#[test]
#[cfg(feature = "go")]
fn test_go_parser_extracts_functions() {
    let parser = MultiLanguageParser::new();
    let source = read_fixture("sample.go");

    let functions = parser
        .extract_functions_from_source(&source, "go")
        .expect("Failed to parse Go");

    // Should find: Add, Subtract, Divide, Sum, NewCalculator
    assert!(functions.len() >= 4, "Expected at least 4 functions, got {}", functions.len());

    let function_names: Vec<&str> = functions.iter().map(|f| f.name.as_str()).collect();
    assert!(function_names.contains(&"Add"), "Missing 'Add' function");
    assert!(function_names.contains(&"Subtract"), "Missing 'Subtract' function");
    assert!(function_names.contains(&"Divide"), "Missing 'Divide' function");
    assert!(function_names.contains(&"Sum"), "Missing 'Sum' function");

    // Check Divide has multiple return types
    let divide_fn = functions.iter().find(|f| f.name == "Divide").unwrap();
    assert!(
        divide_fn.return_type.as_ref().map_or(false, |rt| rt.contains("error")),
        "Divide should return error type"
    );
}

#[test]
#[cfg(feature = "go")]
fn test_go_parser_extracts_structs_with_methods() {
    let parser = MultiLanguageParser::new();
    let source = read_fixture("sample.go");

    let classes = parser
        .extract_classes_from_source(&source, "go")
        .expect("Failed to parse Go");

    assert!(!classes.is_empty(), "Expected at least 1 struct");

    let calculator = classes.iter().find(|c| c.name == "Calculator");
    assert!(calculator.is_some(), "Missing 'Calculator' struct");

    let calc = calculator.unwrap();
    let method_names: Vec<&str> = calc.methods.iter().map(|m| m.name.as_str()).collect();

    assert!(method_names.contains(&"Add"), "Calculator missing 'Add' method");
    assert!(method_names.contains(&"GetValue"), "Calculator missing 'GetValue' method");
    assert!(method_names.contains(&"Reset"), "Calculator missing 'Reset' method");
}

// =============================================================================
// Java Parser Integration Tests
// =============================================================================

#[test]
#[cfg(feature = "java")]
fn test_java_parser_extracts_classes() {
    let parser = MultiLanguageParser::new();
    let source = read_fixture("sample.java");

    let classes = parser
        .extract_classes_from_source(&source, "java")
        .expect("Failed to parse Java");

    // Should find: MathUtils, Calculator
    assert!(classes.len() >= 1, "Expected at least 1 class, got {}", classes.len());

    // Check for MathUtils or Calculator
    let class_names: Vec<&str> = classes.iter().map(|c| c.name.as_str()).collect();
    let has_expected = class_names.contains(&"MathUtils") || class_names.contains(&"Calculator");
    assert!(has_expected, "Missing expected class. Found: {:?}", class_names);
}

#[test]
#[cfg(feature = "java")]
fn test_java_parser_extracts_methods() {
    let parser = MultiLanguageParser::new();
    let source = read_fixture("sample.java");

    let classes = parser
        .extract_classes_from_source(&source, "java")
        .expect("Failed to parse Java");

    // Find a class with methods
    let class_with_methods = classes.iter().find(|c| !c.methods.is_empty());
    assert!(class_with_methods.is_some(), "Expected at least one class with methods");

    let class = class_with_methods.unwrap();
    assert!(!class.methods.is_empty(), "Class should have methods");
}

// =============================================================================
// Rust Parser Integration Tests
// =============================================================================

#[test]
#[cfg(feature = "rust")]
fn test_rust_parser_extracts_functions() {
    let parser = MultiLanguageParser::new();
    let source = read_fixture("sample.rs");

    let functions = parser
        .extract_functions_from_source(&source, "rust")
        .expect("Failed to parse Rust");

    // Should find: add, subtract, divide, fetch_data
    assert!(functions.len() >= 3, "Expected at least 3 functions, got {}", functions.len());

    let function_names: Vec<&str> = functions.iter().map(|f| f.name.as_str()).collect();
    assert!(function_names.contains(&"add"), "Missing 'add' function");
    assert!(function_names.contains(&"subtract"), "Missing 'subtract' function");
    assert!(function_names.contains(&"divide"), "Missing 'divide' function");
}

#[test]
#[cfg(feature = "rust")]
fn test_rust_parser_extracts_impl_blocks() {
    let parser = MultiLanguageParser::new();
    let source = read_fixture("sample.rs");

    let classes = parser
        .extract_classes_from_source(&source, "rust")
        .expect("Failed to parse Rust");

    assert!(!classes.is_empty(), "Expected at least 1 impl block");

    let calculator = classes.iter().find(|c| c.name == "Calculator");
    assert!(calculator.is_some(), "Missing 'Calculator' impl");

    let calc = calculator.unwrap();
    let method_names: Vec<&str> = calc.methods.iter().map(|m| m.name.as_str()).collect();

    assert!(method_names.contains(&"new"), "Calculator missing 'new' method");
    assert!(method_names.contains(&"add"), "Calculator missing 'add' method");
    assert!(method_names.contains(&"get_value"), "Calculator missing 'get_value' method");
}

// =============================================================================
// Multi-Language Parser Tests
// =============================================================================

#[test]
fn test_multi_language_parser_supported_languages() {
    let parser = MultiLanguageParser::new();
    let languages = parser.supported_languages();

    // At least one language should be supported
    assert!(!languages.is_empty(), "No languages supported");

    #[cfg(feature = "typescript")]
    assert!(languages.contains(&"typescript"), "TypeScript not in supported languages");

    #[cfg(feature = "python")]
    assert!(languages.contains(&"python"), "Python not in supported languages");

    #[cfg(feature = "go")]
    assert!(languages.contains(&"go"), "Go not in supported languages");

    #[cfg(feature = "java")]
    assert!(languages.contains(&"java"), "Java not in supported languages");

    #[cfg(feature = "rust")]
    assert!(languages.contains(&"rust"), "Rust not in supported languages");
}

#[test]
fn test_multi_language_parser_supported_extensions() {
    let parser = MultiLanguageParser::new();
    let extensions = parser.supported_extensions();

    assert!(!extensions.is_empty(), "No extensions supported");

    #[cfg(feature = "typescript")]
    {
        assert!(extensions.contains(&"ts"), "Missing .ts extension");
        assert!(extensions.contains(&"tsx"), "Missing .tsx extension");
    }

    #[cfg(feature = "python")]
    assert!(extensions.contains(&"py"), "Missing .py extension");

    #[cfg(feature = "go")]
    assert!(extensions.contains(&"go"), "Missing .go extension");

    #[cfg(feature = "java")]
    assert!(extensions.contains(&"java"), "Missing .java extension");

    #[cfg(feature = "rust")]
    assert!(extensions.contains(&"rs"), "Missing .rs extension");
}

#[test]
fn test_unsupported_language_returns_error() {
    let parser = MultiLanguageParser::new();

    let result = parser.parse_with_language("some code", "cobol");
    assert!(result.is_err(), "Expected error for unsupported language");
}
