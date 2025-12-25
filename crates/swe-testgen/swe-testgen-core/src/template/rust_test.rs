//! Rust test template for native Rust unit tests.

use swe_testgen_spi::{FrameworkTemplate, TestCase};

/// Rust test template
pub struct RustTestTemplate;

impl Default for RustTestTemplate {
    fn default() -> Self {
        Self::new()
    }
}

impl RustTestTemplate {
    pub fn new() -> Self {
        Self
    }

    /// Convert a test name to a valid Rust test function name
    fn to_test_fn_name(name: &str) -> String {
        name.to_lowercase()
            .replace([' ', '-'], "_")
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '_')
            .collect::<String>()
    }
}

impl FrameworkTemplate for RustTestTemplate {
    fn framework(&self) -> &str {
        "rust_test"
    }

    fn language(&self) -> &str {
        "rust"
    }

    fn render_test(&self, test_case: &TestCase) -> String {
        let mut output = String::new();
        let fn_name = Self::to_test_fn_name(&test_case.name);

        // Test attribute
        output.push_str("    #[test]\n");
        output.push_str(&format!("    fn {}() {{\n", fn_name));

        // Setup
        if let Some(setup) = &test_case.setup {
            output.push_str("        // Setup\n");
            for line in setup.lines() {
                if !line.trim().is_empty() {
                    output.push_str(&format!("        {}\n", line));
                }
            }
            output.push('\n');
        }

        // Action
        output.push_str("        // Action\n");
        for line in test_case.action.lines() {
            if !line.trim().is_empty() {
                output.push_str(&format!("        {}\n", line));
            }
        }
        output.push('\n');

        // Assertions
        output.push_str("        // Assertions\n");
        for assertion in &test_case.assertions {
            // Check if assertion already has assert! macro
            if assertion.trim().starts_with("assert") {
                output.push_str(&format!("        {};\n", assertion.trim_end_matches(';')));
            } else {
                output.push_str(&format!("        assert!({});\n", assertion));
            }
        }

        // Teardown
        if let Some(teardown) = &test_case.teardown {
            output.push('\n');
            output.push_str("        // Teardown\n");
            for line in teardown.lines() {
                if !line.trim().is_empty() {
                    output.push_str(&format!("        {}\n", line));
                }
            }
        }

        output.push_str("    }\n");

        output
    }

    fn render_suite(&self, name: &str, tests: &[TestCase]) -> String {
        let mut output = String::new();

        // Module imports (if needed)
        output.push_str("use super::*;\n\n");

        // Test module
        output.push_str("#[cfg(test)]\n");
        output.push_str(&format!("mod {} {{\n", Self::to_test_fn_name(name)));
        output.push_str("    use super::*;\n\n");

        // Render each test
        for test in tests {
            output.push_str(&self.render_test(test));
            output.push('\n');
        }

        output.push_str("}\n");

        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_framework_name() {
        let template = RustTestTemplate::new();
        assert_eq!(template.framework(), "rust_test");
    }

    #[test]
    fn test_language() {
        let template = RustTestTemplate::new();
        assert_eq!(template.language(), "rust");
    }

    #[test]
    fn test_to_test_fn_name() {
        assert_eq!(
            RustTestTemplate::to_test_fn_name("adds two numbers"),
            "adds_two_numbers"
        );
        assert_eq!(
            RustTestTemplate::to_test_fn_name("test-with-dashes"),
            "test_with_dashes"
        );
    }

    #[test]
    fn test_render_simple_test() {
        let template = RustTestTemplate::new();
        let test_case = TestCase {
            name: "adds two numbers".to_string(),
            target: "add".to_string(),
            setup: None,
            action: "let result = add(2, 3);".to_string(),
            assertions: vec!["result == 5".to_string()],
            teardown: None,
        };

        let result = template.render_test(&test_case);
        assert!(result.contains("#[test]"));
        assert!(result.contains("fn adds_two_numbers()"));
        assert!(result.contains("let result = add(2, 3);"));
        assert!(result.contains("assert!(result == 5)"));
    }

    #[test]
    fn test_render_test_with_assert_macro() {
        let template = RustTestTemplate::new();
        let test_case = TestCase {
            name: "equality check".to_string(),
            target: "func".to_string(),
            setup: None,
            action: "let x = 1;".to_string(),
            assertions: vec!["assert_eq!(x, 1)".to_string()],
            teardown: None,
        };

        let result = template.render_test(&test_case);
        assert!(result.contains("assert_eq!(x, 1);"));
        // Should not double-wrap with assert!
        assert!(!result.contains("assert!(assert_eq!"));
    }

    #[test]
    fn test_render_test_with_setup_teardown() {
        let template = RustTestTemplate::new();
        let test_case = TestCase {
            name: "with resources".to_string(),
            target: "func".to_string(),
            setup: Some("let mut vec = Vec::new();".to_string()),
            action: "vec.push(1);".to_string(),
            assertions: vec!["vec.len() == 1".to_string()],
            teardown: Some("drop(vec);".to_string()),
        };

        let result = template.render_test(&test_case);
        assert!(result.contains("// Setup"));
        assert!(result.contains("let mut vec = Vec::new();"));
        assert!(result.contains("// Teardown"));
        assert!(result.contains("drop(vec);"));
    }

    #[test]
    fn test_render_suite() {
        let template = RustTestTemplate::new();
        let tests = vec![
            TestCase {
                name: "test one".to_string(),
                target: "func".to_string(),
                setup: None,
                action: "let x = 1;".to_string(),
                assertions: vec!["x == 1".to_string()],
                teardown: None,
            },
        ];

        let result = template.render_suite("calculator_tests", &tests);
        assert!(result.contains("#[cfg(test)]"));
        assert!(result.contains("mod calculator_tests {"));
        assert!(result.contains("use super::*;"));
    }
}
