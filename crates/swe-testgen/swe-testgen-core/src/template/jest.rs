//! Jest template for TypeScript/JavaScript testing.

use swe_testgen_spi::{FrameworkTemplate, TestCase};

/// Jest template for TypeScript/JavaScript
pub struct JestTemplate;

impl Default for JestTemplate {
    fn default() -> Self {
        Self::new()
    }
}

impl JestTemplate {
    pub fn new() -> Self {
        Self
    }
}

impl FrameworkTemplate for JestTemplate {
    fn framework(&self) -> &str {
        "jest"
    }

    fn language(&self) -> &str {
        "typescript"
    }

    fn render_test(&self, test_case: &TestCase) -> String {
        let mut output = String::new();

        // Start test block
        output.push_str(&format!("  it('{}', ", test_case.name));

        // Check if test needs async
        let is_async = test_case.action.contains("await")
            || test_case.setup.as_ref().is_some_and(|s| s.contains("await"))
            || test_case.teardown.as_ref().is_some_and(|s| s.contains("await"));

        if is_async {
            output.push_str("async ");
        }

        output.push_str("() => {\n");

        // Setup
        if let Some(setup) = &test_case.setup {
            output.push_str("    // Setup\n");
            for line in setup.lines() {
                output.push_str(&format!("    {}\n", line));
            }
            output.push('\n');
        }

        // Action
        output.push_str("    // Action\n");
        for line in test_case.action.lines() {
            output.push_str(&format!("    {}\n", line));
        }
        output.push('\n');

        // Assertions
        output.push_str("    // Assertions\n");
        for assertion in &test_case.assertions {
            output.push_str(&format!("    expect({});\n", assertion));
        }

        // Teardown
        if let Some(teardown) = &test_case.teardown {
            output.push('\n');
            output.push_str("    // Teardown\n");
            for line in teardown.lines() {
                output.push_str(&format!("    {}\n", line));
            }
        }

        output.push_str("  });\n");

        output
    }

    fn render_suite(&self, name: &str, tests: &[TestCase]) -> String {
        let mut output = String::new();

        // Import statement
        output.push_str(&format!("import {{ {} }} from './{}';\n\n", name, name));

        // Describe block
        output.push_str(&format!("describe('{}', () => {{\n", name));

        // Render each test
        for test in tests {
            output.push_str(&self.render_test(test));
            output.push('\n');
        }

        output.push_str("});\n");

        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_framework_name() {
        let template = JestTemplate::new();
        assert_eq!(template.framework(), "jest");
    }

    #[test]
    fn test_language() {
        let template = JestTemplate::new();
        assert_eq!(template.language(), "typescript");
    }

    #[test]
    fn test_render_simple_test() {
        let template = JestTemplate::new();
        let test_case = TestCase {
            name: "adds two numbers".to_string(),
            target: "add".to_string(),
            setup: None,
            action: "const result = add(2, 3)".to_string(),
            assertions: vec!["result).toBe(5".to_string()],
            teardown: None,
        };

        let result = template.render_test(&test_case);
        assert!(result.contains("it('adds two numbers'"));
        assert!(result.contains("const result = add(2, 3)"));
        assert!(result.contains("expect(result).toBe(5)"));
    }

    #[test]
    fn test_render_async_test() {
        let template = JestTemplate::new();
        let test_case = TestCase {
            name: "fetches data".to_string(),
            target: "fetchData".to_string(),
            setup: None,
            action: "const result = await fetchData()".to_string(),
            assertions: vec!["result).toBeDefined()".to_string()],
            teardown: None,
        };

        let result = template.render_test(&test_case);
        assert!(result.contains("async ()"));
    }

    #[test]
    fn test_render_suite() {
        let template = JestTemplate::new();
        let tests = vec![
            TestCase {
                name: "test 1".to_string(),
                target: "func".to_string(),
                setup: None,
                action: "const x = 1".to_string(),
                assertions: vec!["x).toBe(1".to_string()],
                teardown: None,
            },
        ];

        let result = template.render_suite("MyModule", &tests);
        assert!(result.contains("import { MyModule } from './MyModule'"));
        assert!(result.contains("describe('MyModule'"));
    }
}
