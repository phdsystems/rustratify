//! Mockito + JUnit 5 template for Java testing with mocks.

use swe_testgen_spi::{FrameworkTemplate, TestCase};

/// Mockito + JUnit 5 template for Java
pub struct MockitoTemplate;

impl Default for MockitoTemplate {
    fn default() -> Self {
        Self::new()
    }
}

impl MockitoTemplate {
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

    /// Check if the test case uses mocking patterns
    #[allow(dead_code)]
    fn uses_mocking(test_case: &TestCase) -> bool {
        let setup_has_mock = test_case.setup.as_ref().is_some_and(|s|
            s.contains("when(") ||
            s.contains("mock") ||
            s.contains("Mock") ||
            s.contains("doReturn") ||
            s.contains("thenReturn")
        );

        let action_has_mock = test_case.action.contains("when(") ||
            test_case.action.contains("doReturn") ||
            test_case.action.contains("thenReturn");

        let assertions_have_verify = test_case.assertions.iter().any(|a|
            a.contains("verify(") ||
            a.contains("verify ") ||
            a.contains("times(") ||
            a.contains("never()")
        );

        setup_has_mock || action_has_mock || assertions_have_verify
    }

    /// Check if the test case has exception assertions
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

impl FrameworkTemplate for MockitoTemplate {
    fn framework(&self) -> &str {
        "mockito"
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

        // Setup/Arrange section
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

        // Action/Act section
        output.push_str("        // Act\n");
        for line in test_case.action.lines() {
            if !line.trim().is_empty() {
                output.push_str(&format!("        {}\n", line));
            }
        }
        output.push('\n');

        // Assertions/Assert section
        output.push_str("        // Assert\n");
        for assertion in &test_case.assertions {
            let formatted_assertion = if assertion.starts_with("verify(") ||
                assertion.starts_with("assert") ||
                assertion.starts_with("assertEquals") ||
                assertion.starts_with("assertNull") ||
                assertion.starts_with("assertNotNull") ||
                assertion.starts_with("assertTrue") ||
                assertion.starts_with("assertFalse") {
                format!("        {};\n", assertion)
            } else if assertion.contains("verify(") {
                // Already contains verify, just add semicolon
                format!("        {};\n", assertion)
            } else {
                // Default to assertEquals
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
        output.push_str("import org.junit.jupiter.api.extension.ExtendWith;\n");
        output.push_str("import org.mockito.*;\n");
        output.push_str("import org.mockito.junit.jupiter.MockitoExtension;\n");
        output.push_str("import static org.mockito.Mockito.*;\n");
        output.push_str("import static org.junit.jupiter.api.Assertions.*;\n");

        // Check if any test has exception assertions
        let has_exceptions = tests.iter().any(Self::has_exception_assertion);
        if has_exceptions {
            output.push_str("import static org.junit.jupiter.api.Assertions.assertThrows;\n");
        }

        output.push('\n');

        // Class declaration with MockitoExtension
        output.push_str("@ExtendWith(MockitoExtension.class)\n");
        output.push_str(&format!("class {} {{\n", class_name));

        // Add mock fields section as a placeholder
        output.push('\n');
        output.push_str("    @Mock\n");
        output.push_str("    private DependencyClass mockDependency;\n");
        output.push('\n');
        output.push_str("    @InjectMocks\n");
        output.push_str(&format!("    private {} {};\n",
            name,
            name.chars().next().unwrap().to_lowercase().collect::<String>() + &name[1..]
        ));
        output.push('\n');

        // @BeforeEach setup method
        output.push_str("    @BeforeEach\n");
        output.push_str("    void setUp() {\n");
        output.push_str("        // Additional setup if needed\n");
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
        output.push_str("        // Cleanup if needed\n");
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
        let template = MockitoTemplate::new();
        assert_eq!(template.framework(), "mockito");
    }

    #[test]
    fn test_language() {
        let template = MockitoTemplate::new();
        assert_eq!(template.language(), "java");
    }

    #[test]
    fn test_to_test_method_name() {
        assert_eq!(
            MockitoTemplate::to_test_method_name("validates user input"),
            "testValidatesUserInput"
        );
        assert_eq!(
            MockitoTemplate::to_test_method_name("test with spaces"),
            "testWithSpaces"
        );
    }

    #[test]
    fn test_to_class_name() {
        assert_eq!(
            MockitoTemplate::to_class_name("UserService"),
            "UserServiceTest"
        );
        assert_eq!(
            MockitoTemplate::to_class_name("order-processor"),
            "OrderProcessorTest"
        );
    }

    #[test]
    fn test_uses_mocking() {
        let test_with_mock = TestCase {
            name: "test with mock".to_string(),
            target: "method".to_string(),
            setup: Some("when(mockDep.call()).thenReturn(value);".to_string()),
            action: "result = service.method();".to_string(),
            assertions: vec!["verify(mockDep).call()".to_string()],
            teardown: None,
        };

        assert!(MockitoTemplate::uses_mocking(&test_with_mock));

        let test_without_mock = TestCase {
            name: "simple test".to_string(),
            target: "method".to_string(),
            setup: None,
            action: "int result = calc.add(1, 2);".to_string(),
            assertions: vec!["3, result".to_string()],
            teardown: None,
        };

        assert!(!MockitoTemplate::uses_mocking(&test_without_mock));
    }

    #[test]
    fn test_render_test_with_mocking() {
        let template = MockitoTemplate::new();
        let test_case = TestCase {
            name: "calls dependency method".to_string(),
            target: "process".to_string(),
            setup: Some("when(mockRepository.findById(1)).thenReturn(user);".to_string()),
            action: "User result = userService.process(1);".to_string(),
            assertions: vec![
                "user, result".to_string(),
                "verify(mockRepository).findById(1)".to_string(),
            ],
            teardown: None,
        };

        let result = template.render_test(&test_case);
        assert!(result.contains("@DisplayName(\"calls dependency method\")"));
        assert!(result.contains("@Test"));
        assert!(result.contains("void testCallsDependencyMethod()"));
        assert!(result.contains("// Arrange"));
        assert!(result.contains("when(mockRepository.findById(1)).thenReturn(user);"));
        assert!(result.contains("// Act"));
        assert!(result.contains("User result = userService.process(1);"));
        assert!(result.contains("// Assert"));
        assert!(result.contains("assertEquals(user, result);"));
        assert!(result.contains("verify(mockRepository).findById(1);"));
    }

    #[test]
    fn test_render_suite() {
        let template = MockitoTemplate::new();
        let tests = vec![
            TestCase {
                name: "test retrieval".to_string(),
                target: "get".to_string(),
                setup: Some("when(mockRepo.get()).thenReturn(data);".to_string()),
                action: "Data result = service.get();".to_string(),
                assertions: vec!["verify(mockRepo).get()".to_string()],
                teardown: None,
            },
        ];

        let result = template.render_suite("UserService", &tests);
        assert!(result.contains("import org.junit.jupiter.api.*;"));
        assert!(result.contains("import org.junit.jupiter.api.extension.ExtendWith;"));
        assert!(result.contains("import org.mockito.*;"));
        assert!(result.contains("import org.mockito.junit.jupiter.MockitoExtension;"));
        assert!(result.contains("import static org.mockito.Mockito.*;"));
        assert!(result.contains("import static org.junit.jupiter.api.Assertions.*;"));
        assert!(result.contains("@ExtendWith(MockitoExtension.class)"));
        assert!(result.contains("class UserServiceTest {"));
        assert!(result.contains("@Mock"));
        assert!(result.contains("private DependencyClass mockDependency;"));
        assert!(result.contains("@InjectMocks"));
        assert!(result.contains("private UserService userService;"));
        assert!(result.contains("@BeforeEach"));
        assert!(result.contains("void setUp()"));
        assert!(result.contains("@AfterEach"));
        assert!(result.contains("void tearDown()"));
    }

    #[test]
    fn test_render_verify_assertions() {
        let template = MockitoTemplate::new();
        let test_case = TestCase {
            name: "verifies calls".to_string(),
            target: "method".to_string(),
            setup: None,
            action: "service.execute();".to_string(),
            assertions: vec![
                "verify(mockDep, times(1)).call()".to_string(),
                "verify(mockDep, never()).otherCall()".to_string(),
            ],
            teardown: None,
        };

        let result = template.render_test(&test_case);
        assert!(result.contains("verify(mockDep, times(1)).call();"));
        assert!(result.contains("verify(mockDep, never()).otherCall();"));
    }
}
