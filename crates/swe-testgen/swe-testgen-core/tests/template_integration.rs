//! Integration tests for test framework templates.
//!
//! These tests verify that templates generate valid, well-formed test code.

use swe_testgen_core::{
    JestTemplate, VitestTemplate, PytestTemplate, RustTestTemplate,
    JUnitTemplate, GoTestTemplate,
};
use swe_testgen_spi::{FrameworkTemplate, TestCase};

fn create_simple_test_case() -> TestCase {
    TestCase {
        name: "adds two numbers correctly".to_string(),
        target: "add".to_string(),
        setup: None,
        action: "result = add(2, 3)".to_string(),
        assertions: vec!["result == 5".to_string()],
        teardown: None,
    }
}

fn create_test_case_with_setup() -> TestCase {
    TestCase {
        name: "calculator adds to value".to_string(),
        target: "Calculator.add".to_string(),
        setup: Some("calc = Calculator(10)".to_string()),
        action: "calc.add(5)".to_string(),
        assertions: vec!["calc.get_value() == 15".to_string()],
        teardown: Some("calc.reset()".to_string()),
    }
}

fn create_test_cases() -> Vec<TestCase> {
    vec![
        TestCase {
            name: "adds positive numbers".to_string(),
            target: "add".to_string(),
            setup: None,
            action: "result = add(2, 3)".to_string(),
            assertions: vec!["result == 5".to_string()],
            teardown: None,
        },
        TestCase {
            name: "adds negative numbers".to_string(),
            target: "add".to_string(),
            setup: None,
            action: "result = add(-2, -3)".to_string(),
            assertions: vec!["result == -5".to_string()],
            teardown: None,
        },
        TestCase {
            name: "subtracts numbers".to_string(),
            target: "subtract".to_string(),
            setup: None,
            action: "result = subtract(10, 4)".to_string(),
            assertions: vec!["result == 6".to_string()],
            teardown: None,
        },
    ]
}

// =============================================================================
// Jest Template Integration Tests
// =============================================================================

#[test]
fn test_jest_template_generates_valid_structure() {
    let template = JestTemplate::new();
    let test_case = create_simple_test_case();

    let output = template.render_test(&test_case);

    // Should have Jest structure
    assert!(output.contains("it("), "Missing it() block");
    assert!(output.contains("expect("), "Missing expect() assertion");
    assert!(output.contains("adds two numbers correctly"), "Missing test name");
}

#[test]
fn test_jest_template_suite_has_describe_block() {
    let template = JestTemplate::new();
    let tests = create_test_cases();

    let output = template.render_suite("math_utils", &tests);

    assert!(output.contains("describe("), "Missing describe() block");
    assert!(output.contains("math_utils"), "Missing suite name");
    assert!(output.contains("adds positive numbers"), "Missing first test");
    assert!(output.contains("subtracts numbers"), "Missing last test");
}

#[test]
fn test_jest_framework_metadata() {
    let template = JestTemplate::new();

    assert_eq!(template.framework(), "jest");
    assert_eq!(template.language(), "typescript");
}

// =============================================================================
// Vitest Template Integration Tests
// =============================================================================

#[test]
fn test_vitest_template_generates_valid_structure() {
    let template = VitestTemplate::new();
    let test_case = create_simple_test_case();

    let output = template.render_test(&test_case);

    assert!(output.contains("it(") || output.contains("test("), "Missing test block");
    assert!(output.contains("expect("), "Missing expect() assertion");
}

#[test]
fn test_vitest_framework_metadata() {
    let template = VitestTemplate::new();

    assert_eq!(template.framework(), "vitest");
    assert_eq!(template.language(), "typescript");
}

// =============================================================================
// pytest Template Integration Tests
// =============================================================================

#[test]
fn test_pytest_template_generates_valid_structure() {
    let template = PytestTemplate::new();
    let test_case = create_simple_test_case();

    let output = template.render_test(&test_case);

    // Should have pytest structure (def test_xxx)
    assert!(output.contains("def test_"), "Missing test function definition");
    assert!(output.contains("assert"), "Missing assert statement");
}

#[test]
fn test_pytest_template_with_setup_teardown() {
    let template = PytestTemplate::new();
    let test_case = create_test_case_with_setup();

    let output = template.render_test(&test_case);

    assert!(output.contains("def test_"), "Missing test function");
    // Setup should be in the test
    assert!(output.contains("Calculator") || output.contains("calc"), "Missing setup code");
}

#[test]
fn test_pytest_template_suite_generates_class() {
    let template = PytestTemplate::new();
    let tests = create_test_cases();

    let output = template.render_suite("math_utils", &tests);

    assert!(output.contains("class Test"), "Missing test class");
    assert!(output.contains("def test_"), "Missing test methods");
}

#[test]
fn test_pytest_framework_metadata() {
    let template = PytestTemplate::new();

    assert_eq!(template.framework(), "pytest");
    assert_eq!(template.language(), "python");
}

// =============================================================================
// Rust Test Template Integration Tests
// =============================================================================

#[test]
fn test_rust_template_generates_valid_structure() {
    let template = RustTestTemplate::new();
    let test_case = create_simple_test_case();

    let output = template.render_test(&test_case);

    assert!(output.contains("#[test]"), "Missing #[test] attribute");
    assert!(output.contains("fn "), "Missing test function");
    assert!(output.contains("assert"), "Missing assertion");
}

#[test]
fn test_rust_template_suite_has_mod_tests() {
    let template = RustTestTemplate::new();
    let tests = create_test_cases();

    let output = template.render_suite("math_utils", &tests);

    assert!(output.contains("#[cfg(test)]"), "Missing #[cfg(test)]");
    assert!(output.contains("mod "), "Missing tests module");
    assert!(output.contains("#[test]"), "Missing #[test] attribute");
}

#[test]
fn test_rust_framework_metadata() {
    let template = RustTestTemplate::new();

    assert_eq!(template.framework(), "rust_test");
    assert_eq!(template.language(), "rust");
}

// =============================================================================
// JUnit Template Integration Tests
// =============================================================================

#[test]
fn test_junit_template_generates_valid_structure() {
    let template = JUnitTemplate::new();
    let test_case = create_simple_test_case();

    let output = template.render_test(&test_case);

    assert!(output.contains("@Test"), "Missing @Test annotation");
    assert!(output.contains("void test") || output.contains("public void"), "Missing test method");
    assert!(
        output.contains("assert") || output.contains("Assert"),
        "Missing assertion"
    );
}

#[test]
fn test_junit_template_suite_generates_class() {
    let template = JUnitTemplate::new();
    let tests = create_test_cases();

    let output = template.render_suite("math_utils", &tests);

    assert!(output.contains("class") && output.contains("Test"), "Missing test class");
    assert!(output.contains("@Test"), "Missing @Test annotations");
    assert!(output.contains("import"), "Missing imports");
}

#[test]
fn test_junit_framework_metadata() {
    let template = JUnitTemplate::new();

    assert_eq!(template.framework(), "junit");
    assert_eq!(template.language(), "java");
}

// =============================================================================
// Go Test Template Integration Tests
// =============================================================================

#[test]
fn test_go_template_generates_valid_structure() {
    let template = GoTestTemplate::new();
    let test_case = create_simple_test_case();

    let output = template.render_test(&test_case);

    // Go render_test generates a t.Run subtest
    assert!(output.contains("t.Run"), "Missing t.Run subtest");
    assert!(output.contains("*testing.T"), "Missing testing.T parameter");
    assert!(output.contains("if") || output.contains("t.Error"),
            "Missing assertion logic");
}

#[test]
fn test_go_template_suite_has_package() {
    let template = GoTestTemplate::new();
    let tests = create_test_cases();

    let output = template.render_suite("math_utils", &tests);

    assert!(output.contains("package"), "Missing package declaration");
    assert!(output.contains("import") && output.contains("testing"), "Missing testing import");
    assert!(output.contains("func Test"), "Missing Test functions");
}

#[test]
fn test_go_template_uses_subtests() {
    let template = GoTestTemplate::new();
    let tests = create_test_cases();

    let output = template.render_suite("math_utils", &tests);

    // Go template should use t.Run for subtests when multiple tests target same function
    assert!(output.contains("t.Run"), "Missing t.Run subtests");
}

#[test]
fn test_go_framework_metadata() {
    let template = GoTestTemplate::new();

    assert_eq!(template.framework(), "go_test");
    assert_eq!(template.language(), "go");
}

// =============================================================================
// Cross-Template Consistency Tests
// =============================================================================

#[test]
fn test_all_templates_handle_empty_assertions() {
    let test_case = TestCase {
        name: "empty test".to_string(),
        target: "func".to_string(),
        setup: None,
        action: "call()".to_string(),
        assertions: vec![],
        teardown: None,
    };

    // All templates should handle empty assertions without panicking
    let jest = JestTemplate::new();
    let _ = jest.render_test(&test_case);

    let pytest = PytestTemplate::new();
    let _ = pytest.render_test(&test_case);

    let rust_test = RustTestTemplate::new();
    let _ = rust_test.render_test(&test_case);

    let junit = JUnitTemplate::new();
    let _ = junit.render_test(&test_case);

    let go_test = GoTestTemplate::new();
    let _ = go_test.render_test(&test_case);
}

#[test]
fn test_all_templates_handle_multiple_assertions() {
    let test_case = TestCase {
        name: "multiple checks".to_string(),
        target: "func".to_string(),
        setup: None,
        action: "result = func()".to_string(),
        assertions: vec![
            "result != null".to_string(),
            "result.value > 0".to_string(),
            "result.valid == true".to_string(),
        ],
        teardown: None,
    };

    let jest = JestTemplate::new();
    let output = jest.render_test(&test_case);
    assert!(output.matches("expect(").count() >= 3, "Jest should have multiple expects");

    let pytest = PytestTemplate::new();
    let output = pytest.render_test(&test_case);
    assert!(output.matches("assert").count() >= 3, "pytest should have multiple asserts");

    let go_test = GoTestTemplate::new();
    let output = go_test.render_test(&test_case);
    // Go wraps assertions in if statements
    assert!(output.matches("if").count() >= 1 || output.matches("t.Error").count() >= 1,
            "Go should have assertion checks");
}
