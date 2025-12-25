//! pytest template for Python testing.

use swe_testgen_spi::{FrameworkTemplate, TestCase};

/// pytest template for Python
pub struct PytestTemplate;

impl Default for PytestTemplate {
    fn default() -> Self {
        Self::new()
    }
}

impl PytestTemplate {
    pub fn new() -> Self {
        Self
    }

    /// Convert a test name to a valid Python test method name
    fn to_test_method_name(name: &str) -> String {
        format!(
            "test_{}",
            name.to_lowercase()
                .replace([' ', '-'], "_")
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == '_')
                .collect::<String>()
        )
    }

    /// Convert a target name to a valid Python class name
    fn to_class_name(name: &str) -> String {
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
}

impl FrameworkTemplate for PytestTemplate {
    fn framework(&self) -> &str {
        "pytest"
    }

    fn language(&self) -> &str {
        "python"
    }

    fn render_test(&self, test_case: &TestCase) -> String {
        let mut output = String::new();
        let method_name = Self::to_test_method_name(&test_case.name);

        // Method definition
        output.push_str(&format!("    def {}(self):\n", method_name));
        output.push_str(&format!("        \"\"\"Test: {}\"\"\"\n", test_case.name));

        // Setup
        if let Some(setup) = &test_case.setup {
            output.push_str("        # Setup\n");
            for line in setup.lines() {
                if !line.trim().is_empty() {
                    output.push_str(&format!("        {}\n", line));
                }
            }
            output.push('\n');
        }

        // Action
        output.push_str("        # Action\n");
        for line in test_case.action.lines() {
            if !line.trim().is_empty() {
                output.push_str(&format!("        {}\n", line));
            }
        }
        output.push('\n');

        // Assertions
        output.push_str("        # Assertions\n");
        for assertion in &test_case.assertions {
            output.push_str(&format!("        assert {}\n", assertion));
        }

        // Teardown
        if let Some(teardown) = &test_case.teardown {
            output.push('\n');
            output.push_str("        # Teardown\n");
            for line in teardown.lines() {
                if !line.trim().is_empty() {
                    output.push_str(&format!("        {}\n", line));
                }
            }
        }

        output
    }

    fn render_suite(&self, name: &str, tests: &[TestCase]) -> String {
        let mut output = String::new();
        let class_name = Self::to_class_name(name);

        // Import pytest
        output.push_str("import pytest\n");

        // Import the module being tested
        output.push_str(&format!("from {} import *\n\n", name));

        // Class definition
        output.push_str(&format!("class {}:\n", class_name));
        output.push_str(&format!("    \"\"\"Test suite for {}\"\"\"\n\n", name));

        // Render each test method
        for test in tests {
            output.push_str(&self.render_test(test));
            output.push('\n');
        }

        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_framework_name() {
        let template = PytestTemplate::new();
        assert_eq!(template.framework(), "pytest");
    }

    #[test]
    fn test_language() {
        let template = PytestTemplate::new();
        assert_eq!(template.language(), "python");
    }

    #[test]
    fn test_to_test_method_name() {
        assert_eq!(
            PytestTemplate::to_test_method_name("adds two numbers"),
            "test_adds_two_numbers"
        );
        assert_eq!(
            PytestTemplate::to_test_method_name("test-with-dashes"),
            "test_test_with_dashes"
        );
    }

    #[test]
    fn test_to_class_name() {
        assert_eq!(
            PytestTemplate::to_class_name("my_module"),
            "TestMyModule"
        );
        assert_eq!(
            PytestTemplate::to_class_name("calculator"),
            "TestCalculator"
        );
    }

    #[test]
    fn test_render_simple_test() {
        let template = PytestTemplate::new();
        let test_case = TestCase {
            name: "adds two numbers".to_string(),
            target: "add".to_string(),
            setup: None,
            action: "result = add(2, 3)".to_string(),
            assertions: vec!["result == 5".to_string()],
            teardown: None,
        };

        let result = template.render_test(&test_case);
        assert!(result.contains("def test_adds_two_numbers(self)"));
        assert!(result.contains("result = add(2, 3)"));
        assert!(result.contains("assert result == 5"));
    }

    #[test]
    fn test_render_test_with_setup_teardown() {
        let template = PytestTemplate::new();
        let test_case = TestCase {
            name: "database operation".to_string(),
            target: "db".to_string(),
            setup: Some("db = Database()".to_string()),
            action: "result = db.query('SELECT * FROM users')".to_string(),
            assertions: vec!["len(result) > 0".to_string()],
            teardown: Some("db.close()".to_string()),
        };

        let result = template.render_test(&test_case);
        assert!(result.contains("# Setup"));
        assert!(result.contains("db = Database()"));
        assert!(result.contains("# Teardown"));
        assert!(result.contains("db.close()"));
    }

    #[test]
    fn test_render_suite() {
        let template = PytestTemplate::new();
        let tests = vec![
            TestCase {
                name: "test one".to_string(),
                target: "func".to_string(),
                setup: None,
                action: "x = 1".to_string(),
                assertions: vec!["x == 1".to_string()],
                teardown: None,
            },
        ];

        let result = template.render_suite("calculator", &tests);
        assert!(result.contains("import pytest"));
        assert!(result.contains("from calculator import *"));
        assert!(result.contains("class TestCalculator:"));
    }
}
