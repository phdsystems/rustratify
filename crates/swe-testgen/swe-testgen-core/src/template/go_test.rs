//! Go testing package template.

use swe_testgen_spi::{FrameworkTemplate, TestCase};

/// Go testing template
pub struct GoTestTemplate;

impl Default for GoTestTemplate {
    fn default() -> Self {
        Self::new()
    }
}

impl GoTestTemplate {
    pub fn new() -> Self {
        Self
    }

    /// Convert a test name to a valid Go test function name
    fn to_test_fn_name(name: &str) -> String {
        // Go test functions must start with "Test" and be exported
        let cleaned = name
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty())
            .map(|s| {
                let mut chars = s.chars();
                match chars.next() {
                    None => String::new(),
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                }
            })
            .collect::<String>();

        format!("Test{}", cleaned)
    }

    /// Convert a name to a valid Go subtest name
    fn to_subtest_name(name: &str) -> String {
        // Subtest names can be more descriptive
        name.trim().to_string()
    }

    /// Convert a target name to a valid Go test file suffix
    fn to_test_module_name(name: &str) -> String {
        name.to_lowercase()
            .replace(|c: char| !c.is_alphanumeric() && c != '_', "_")
    }
}

impl FrameworkTemplate for GoTestTemplate {
    fn framework(&self) -> &str {
        "go_test"
    }

    fn language(&self) -> &str {
        "go"
    }

    fn render_test(&self, test_case: &TestCase) -> String {
        let mut output = String::new();
        let subtest_name = Self::to_subtest_name(&test_case.name);

        // Use t.Run for subtest
        output.push_str(&format!("\tt.Run(\"{}\", func(t *testing.T) {{\n", subtest_name));

        // Setup
        if let Some(setup) = &test_case.setup {
            output.push_str("\t\t// Setup\n");
            for line in setup.lines() {
                if !line.trim().is_empty() {
                    output.push_str(&format!("\t\t{}\n", line));
                }
            }
            output.push('\n');
        }

        // Teardown setup using t.Cleanup
        if let Some(teardown) = &test_case.teardown {
            output.push_str("\t\t// Cleanup\n");
            output.push_str("\t\tt.Cleanup(func() {\n");
            for line in teardown.lines() {
                if !line.trim().is_empty() {
                    output.push_str(&format!("\t\t\t{}\n", line));
                }
            }
            output.push_str("\t\t})\n\n");
        }

        // Action
        output.push_str("\t\t// Action\n");
        for line in test_case.action.lines() {
            if !line.trim().is_empty() {
                output.push_str(&format!("\t\t{}\n", line));
            }
        }
        output.push('\n');

        // Assertions
        output.push_str("\t\t// Assertions\n");
        for assertion in &test_case.assertions {
            let assertion = assertion.trim();
            // Check if it already starts with t.Errorf or similar
            if assertion.starts_with("t.") {
                output.push_str(&format!("\t\t{}\n", assertion));
            } else {
                // Wrap in if statement with t.Errorf
                output.push_str(&format!("\t\tif !({}) {{\n", assertion));
                output.push_str(&format!("\t\t\tt.Errorf(\"Assertion failed: {}\")\n", assertion.replace('"', "\\\"")));
                output.push_str("\t\t}\n");
            }
        }

        output.push_str("\t})\n");

        output
    }

    fn render_suite(&self, name: &str, tests: &[TestCase]) -> String {
        let mut output = String::new();
        let module_name = Self::to_test_module_name(name);

        // Package declaration
        output.push_str(&format!("package {}_test\n\n", module_name));

        // Imports
        output.push_str("import (\n");
        output.push_str("\t\"testing\"\n");
        // Add any other common imports here
        output.push_str(")\n\n");

        // Group tests by target to create test functions
        let mut grouped_tests: std::collections::HashMap<String, Vec<&TestCase>> = std::collections::HashMap::new();
        for test in tests {
            grouped_tests.entry(test.target.clone()).or_default().push(test);
        }

        // Generate a test function for each target
        for (target, target_tests) in grouped_tests {
            let test_fn_name = Self::to_test_fn_name(&target);
            output.push_str(&format!("func {}(t *testing.T) {{\n", test_fn_name));

            // Render each test as a subtest
            for test in target_tests {
                output.push_str(&self.render_test(test));
                output.push('\n');
            }

            output.push_str("}\n\n");
        }

        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_framework_name() {
        let template = GoTestTemplate::new();
        assert_eq!(template.framework(), "go_test");
    }

    #[test]
    fn test_language() {
        let template = GoTestTemplate::new();
        assert_eq!(template.language(), "go");
    }

    #[test]
    fn test_to_test_fn_name() {
        assert_eq!(
            GoTestTemplate::to_test_fn_name("add two numbers"),
            "TestAddTwoNumbers"
        );
        assert_eq!(
            GoTestTemplate::to_test_fn_name("calculator"),
            "TestCalculator"
        );
        assert_eq!(
            GoTestTemplate::to_test_fn_name("HTTP request handler"),
            "TestHTTPRequestHandler"
        );
    }

    #[test]
    fn test_to_subtest_name() {
        assert_eq!(
            GoTestTemplate::to_subtest_name("adds two numbers"),
            "adds two numbers"
        );
        assert_eq!(
            GoTestTemplate::to_subtest_name("handles error case"),
            "handles error case"
        );
    }

    #[test]
    fn test_to_test_module_name() {
        assert_eq!(
            GoTestTemplate::to_test_module_name("calculator"),
            "calculator"
        );
        assert_eq!(
            GoTestTemplate::to_test_module_name("MyModule"),
            "mymodule"
        );
    }

    #[test]
    fn test_render_simple_test() {
        let template = GoTestTemplate::new();
        let test_case = TestCase {
            name: "adds two numbers".to_string(),
            target: "Add".to_string(),
            setup: None,
            action: "result := Add(2, 3)".to_string(),
            assertions: vec!["result == 5".to_string()],
            teardown: None,
        };

        let result = template.render_test(&test_case);
        assert!(result.contains("t.Run(\"adds two numbers\""));
        assert!(result.contains("result := Add(2, 3)"));
        assert!(result.contains("if !(result == 5)"));
        assert!(result.contains("t.Errorf"));
    }

    #[test]
    fn test_render_test_with_setup_teardown() {
        let template = GoTestTemplate::new();
        let test_case = TestCase {
            name: "database operation".to_string(),
            target: "DB".to_string(),
            setup: Some("db := NewDatabase()".to_string()),
            action: "result := db.Query(\"SELECT * FROM users\")".to_string(),
            assertions: vec!["len(result) > 0".to_string()],
            teardown: Some("db.Close()".to_string()),
        };

        let result = template.render_test(&test_case);
        assert!(result.contains("// Setup"));
        assert!(result.contains("db := NewDatabase()"));
        assert!(result.contains("// Cleanup"));
        assert!(result.contains("t.Cleanup(func()"));
        assert!(result.contains("db.Close()"));
    }

    #[test]
    fn test_render_test_with_custom_assertion() {
        let template = GoTestTemplate::new();
        let test_case = TestCase {
            name: "custom error check".to_string(),
            target: "Process".to_string(),
            setup: None,
            action: "err := Process()".to_string(),
            assertions: vec!["t.Error(err)".to_string()],
            teardown: None,
        };

        let result = template.render_test(&test_case);
        // Should use the custom assertion as-is since it starts with "t."
        assert!(result.contains("t.Error(err)"));
        assert!(!result.contains("if !("));
    }

    #[test]
    fn test_render_suite() {
        let template = GoTestTemplate::new();
        let tests = vec![
            TestCase {
                name: "adds correctly".to_string(),
                target: "Add".to_string(),
                setup: None,
                action: "result := Add(2, 3)".to_string(),
                assertions: vec!["result == 5".to_string()],
                teardown: None,
            },
            TestCase {
                name: "handles negative numbers".to_string(),
                target: "Add".to_string(),
                setup: None,
                action: "result := Add(-1, 1)".to_string(),
                assertions: vec!["result == 0".to_string()],
                teardown: None,
            },
        ];

        let result = template.render_suite("calculator", &tests);
        assert!(result.contains("package calculator_test"));
        assert!(result.contains("import ("));
        assert!(result.contains("\"testing\""));
        assert!(result.contains("func TestAdd(t *testing.T)"));
        assert!(result.contains("t.Run(\"adds correctly\""));
        assert!(result.contains("t.Run(\"handles negative numbers\""));
    }

    #[test]
    fn test_render_suite_multiple_targets() {
        let template = GoTestTemplate::new();
        let tests = vec![
            TestCase {
                name: "adds correctly".to_string(),
                target: "Add".to_string(),
                setup: None,
                action: "result := Add(2, 3)".to_string(),
                assertions: vec!["result == 5".to_string()],
                teardown: None,
            },
            TestCase {
                name: "multiplies correctly".to_string(),
                target: "Multiply".to_string(),
                setup: None,
                action: "result := Multiply(2, 3)".to_string(),
                assertions: vec!["result == 6".to_string()],
                teardown: None,
            },
        ];

        let result = template.render_suite("calculator", &tests);
        // Should have separate test functions for each target
        assert!(result.contains("func TestAdd(t *testing.T)"));
        assert!(result.contains("func TestMultiply(t *testing.T)"));
    }

    #[test]
    fn test_table_driven_pattern() {
        let template = GoTestTemplate::new();
        // Demonstrate table-driven test pattern
        let test_case = TestCase {
            name: "various inputs".to_string(),
            target: "Add".to_string(),
            setup: Some(
                r#"tests := []struct {
        name string
        a, b int
        want int
    }{
        {"positive", 2, 3, 5},
        {"negative", -1, 1, 0},
        {"zeros", 0, 0, 0},
    }"#
                    .to_string(),
            ),
            action: r#"for _, tt := range tests {
        t.Run(tt.name, func(t *testing.T) {
            got := Add(tt.a, tt.b)"#
                .to_string(),
            assertions: vec!["t.Errorf(\"Add(%d, %d) = %d, want %d\", tt.a, tt.b, got, tt.want)".to_string()],
            teardown: Some("})".to_string()),
        };

        let result = template.render_test(&test_case);
        assert!(result.contains("tests := []struct"));
        assert!(result.contains("for _, tt := range tests"));
        assert!(result.contains("t.Cleanup(func()"));
    }
}
