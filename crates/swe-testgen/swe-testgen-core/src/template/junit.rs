//! JUnit 5 template for Java testing.

use swe_testgen_spi::{FrameworkTemplate, TestCase};

/// JUnit 5 template for Java
pub struct JUnitTemplate;

impl Default for JUnitTemplate {
    fn default() -> Self {
        Self::new()
    }
}

impl JUnitTemplate {
    pub fn new() -> Self {
        Self
    }

    /// Convert a test name to a valid Java test method name
    fn to_test_method_name(name: &str) -> String {
        let cleaned = name
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty())
            .enumerate()
            .map(|(i, s)| {
                let mut chars = s.chars();
                match chars.next() {
                    None => String::new(),
                    Some(first) => {
                        if i == 0 {
                            // First word starts with lowercase
                            first.to_lowercase().collect::<String>() + chars.as_str()
                        } else {
                            // Subsequent words start with uppercase
                            first.to_uppercase().collect::<String>() + chars.as_str()
                        }
                    }
                }
            })
            .collect::<String>();

        // Ensure it starts with 'test' if it doesn't already
        if cleaned.starts_with("test") {
            cleaned
        } else {
            format!("test{}", capitalize_first(&cleaned))
        }
    }

    /// Convert a target name to a valid Java class name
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

        format!("{}Test", cleaned)
    }

    /// Check if the action contains an exception assertion
    fn has_exception_assertion(test_case: &TestCase) -> bool {
        test_case.assertions.iter().any(|a|
            a.contains("assertThrows") ||
            a.contains("Exception") ||
            a.contains("throws")
        )
    }
}

/// Helper function to capitalize the first character
fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

impl FrameworkTemplate for JUnitTemplate {
    fn framework(&self) -> &str {
        "junit"
    }

    fn language(&self) -> &str {
        "java"
    }

    fn render_test(&self, test_case: &TestCase) -> String {
        let mut output = String::new();
        let method_name = Self::to_test_method_name(&test_case.name);

        // @DisplayName annotation for readable test names
        output.push_str(&format!("    @DisplayName(\"{}\")\n", test_case.name));

        // @Test annotation
        output.push_str("    @Test\n");

        // Method signature
        output.push_str(&format!("    void {}() {{\n", method_name));

        // Setup section
        if let Some(setup) = &test_case.setup {
            output.push_str("        // Arrange\n");
            for line in setup.lines() {
                if !line.trim().is_empty() {
                    output.push_str(&format!("        {}\n", line));
                }
            }
            output.push('\n');
        } else {
            output.push_str("        // Arrange\n");
        }

        // Action section
        output.push_str("        // Act\n");
        for line in test_case.action.lines() {
            if !line.trim().is_empty() {
                output.push_str(&format!("        {}\n", line));
            }
        }
        output.push('\n');

        // Assertions section
        output.push_str("        // Assert\n");
        for assertion in &test_case.assertions {
            let formatted_assertion = if assertion.starts_with("assert") {
                format!("        {};\n", assertion)
            } else {
                format!("        assertEquals({});\n", assertion)
            };
            output.push_str(&formatted_assertion);
        }

        // Teardown section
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
        let class_name = Self::to_class_name(name);

        // Import statements
        output.push_str("import org.junit.jupiter.api.*;\n");
        output.push_str("import static org.junit.jupiter.api.Assertions.*;\n");

        // Check if any test has exception assertions
        let has_exceptions = tests.iter().any(Self::has_exception_assertion);
        if has_exceptions {
            output.push_str("import static org.junit.jupiter.api.Assertions.assertThrows;\n");
        }

        output.push('\n');

        // Class declaration
        output.push_str(&format!("class {} {{\n", class_name));

        // @BeforeEach setup method
        output.push('\n');
        output.push_str("    @BeforeEach\n");
        output.push_str("    void setUp() {\n");
        output.push_str("        // Common setup for all tests\n");
        output.push_str("    }\n");
        output.push('\n');

        // Render each test method
        for test in tests {
            output.push_str(&self.render_test(test));
            output.push('\n');
        }

        // @AfterEach teardown method
        output.push_str("    @AfterEach\n");
        output.push_str("    void tearDown() {\n");
        output.push_str("        // Common teardown for all tests\n");
        output.push_str("    }\n");

        output.push_str("}\n");

        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_framework_name() {
        let template = JUnitTemplate::new();
        assert_eq!(template.framework(), "junit");
    }

    #[test]
    fn test_language() {
        let template = JUnitTemplate::new();
        assert_eq!(template.language(), "java");
    }

    #[test]
    fn test_to_test_method_name() {
        assert_eq!(
            JUnitTemplate::to_test_method_name("adds two numbers"),
            "testAddsTwoNumbers"
        );
        assert_eq!(
            JUnitTemplate::to_test_method_name("test with dashes"),
            "testWithDashes"
        );
        assert_eq!(
            JUnitTemplate::to_test_method_name("validates input"),
            "testValidatesInput"
        );
    }

    #[test]
    fn test_to_class_name() {
        assert_eq!(
            JUnitTemplate::to_class_name("Calculator"),
            "CalculatorTest"
        );
        assert_eq!(
            JUnitTemplate::to_class_name("my_service"),
            "MyServiceTest"
        );
        assert_eq!(
            JUnitTemplate::to_class_name("user-repository"),
            "UserRepositoryTest"
        );
    }

    #[test]
    fn test_render_simple_test() {
        let template = JUnitTemplate::new();
        let test_case = TestCase {
            name: "adds two numbers".to_string(),
            target: "add".to_string(),
            setup: Some("int a = 2;\n        int b = 3;".to_string()),
            action: "int result = calculator.add(a, b);".to_string(),
            assertions: vec!["expected, result".to_string()],
            teardown: None,
        };

        let result = template.render_test(&test_case);
        assert!(result.contains("@DisplayName(\"adds two numbers\")"));
        assert!(result.contains("@Test"));
        assert!(result.contains("void testAddsTwoNumbers()"));
        assert!(result.contains("// Arrange"));
        assert!(result.contains("int a = 2;"));
        assert!(result.contains("// Act"));
        assert!(result.contains("int result = calculator.add(a, b);"));
        assert!(result.contains("// Assert"));
        assert!(result.contains("assertEquals(expected, result);"));
    }

    #[test]
    fn test_render_test_with_assert_prefix() {
        let template = JUnitTemplate::new();
        let test_case = TestCase {
            name: "test null value".to_string(),
            target: "method".to_string(),
            setup: None,
            action: "String result = obj.method();".to_string(),
            assertions: vec!["assertNull(result)".to_string()],
            teardown: None,
        };

        let result = template.render_test(&test_case);
        assert!(result.contains("assertNull(result);"));
        // Should not double-wrap with assertEquals
        assert!(!result.contains("assertEquals(assertNull"));
    }

    #[test]
    fn test_render_suite() {
        let template = JUnitTemplate::new();
        let tests = vec![
            TestCase {
                name: "test addition".to_string(),
                target: "add".to_string(),
                setup: None,
                action: "int result = calc.add(1, 2);".to_string(),
                assertions: vec!["3, result".to_string()],
                teardown: None,
            },
        ];

        let result = template.render_suite("Calculator", &tests);
        assert!(result.contains("import org.junit.jupiter.api.*;"));
        assert!(result.contains("import static org.junit.jupiter.api.Assertions.*;"));
        assert!(result.contains("class CalculatorTest {"));
        assert!(result.contains("@BeforeEach"));
        assert!(result.contains("void setUp()"));
        assert!(result.contains("@AfterEach"));
        assert!(result.contains("void tearDown()"));
    }

    #[test]
    fn test_has_exception_assertion() {
        let test_case_with_exception = TestCase {
            name: "throws exception".to_string(),
            target: "method".to_string(),
            setup: None,
            action: "obj.method();".to_string(),
            assertions: vec!["assertThrows(IllegalArgumentException.class, () -> obj.method())".to_string()],
            teardown: None,
        };

        assert!(JUnitTemplate::has_exception_assertion(&test_case_with_exception));

        let test_case_without_exception = TestCase {
            name: "normal test".to_string(),
            target: "method".to_string(),
            setup: None,
            action: "int result = obj.method();".to_string(),
            assertions: vec!["5, result".to_string()],
            teardown: None,
        };

        assert!(!JUnitTemplate::has_exception_assertion(&test_case_without_exception));
    }
}
