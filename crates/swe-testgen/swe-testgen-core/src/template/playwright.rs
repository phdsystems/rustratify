//! Playwright template for end-to-end testing.

use swe_testgen_spi::{FrameworkTemplate, TestCase};

/// Playwright template for TypeScript E2E tests
pub struct PlaywrightTemplate;

impl Default for PlaywrightTemplate {
    fn default() -> Self {
        Self::new()
    }
}

impl PlaywrightTemplate {
    pub fn new() -> Self {
        Self
    }
}

impl FrameworkTemplate for PlaywrightTemplate {
    fn framework(&self) -> &str {
        "playwright"
    }

    fn language(&self) -> &str {
        "typescript"
    }

    fn render_test(&self, test_case: &TestCase) -> String {
        let mut output = String::new();

        // Playwright tests are always async with page parameter
        output.push_str(&format!("  test('{}', async ({{ page }}) => {{\n", test_case.name));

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

        // Assertions - convert to Playwright expect
        output.push_str("    // Assertions\n");
        for assertion in &test_case.assertions {
            // If assertion already contains 'await', use it as-is
            if assertion.contains("await") {
                output.push_str(&format!("    await expect({});\n", assertion));
            } else {
                output.push_str(&format!("    expect({});\n", assertion));
            }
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

        // Import Playwright test utilities
        output.push_str("import { test, expect } from '@playwright/test';\n\n");

        // Test describe block
        output.push_str(&format!("test.describe('{}', () => {{\n", name));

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
        let template = PlaywrightTemplate::new();
        assert_eq!(template.framework(), "playwright");
    }

    #[test]
    fn test_language() {
        let template = PlaywrightTemplate::new();
        assert_eq!(template.language(), "typescript");
    }

    #[test]
    fn test_render_simple_test() {
        let template = PlaywrightTemplate::new();
        let test_case = TestCase {
            name: "navigates to home page".to_string(),
            target: "homepage".to_string(),
            setup: Some("await page.goto('http://localhost:3000')".to_string()),
            action: "const title = await page.title()".to_string(),
            assertions: vec!["title).toBe('Home Page'".to_string()],
            teardown: None,
        };

        let result = template.render_test(&test_case);
        assert!(result.contains("test('navigates to home page', async ({ page })"));
        assert!(result.contains("await page.goto"));
        assert!(result.contains("const title = await page.title()"));
        assert!(result.contains("expect(title).toBe('Home Page')"));
    }

    #[test]
    fn test_render_test_with_page_interactions() {
        let template = PlaywrightTemplate::new();
        let test_case = TestCase {
            name: "clicks button".to_string(),
            target: "button".to_string(),
            setup: None,
            action: "await page.click('button#submit')".to_string(),
            assertions: vec!["page.locator('.success')).toBeVisible()".to_string()],
            teardown: None,
        };

        let result = template.render_test(&test_case);
        assert!(result.contains("async ({ page })"));
        assert!(result.contains("await page.click"));
    }

    #[test]
    fn test_render_suite() {
        let template = PlaywrightTemplate::new();
        let tests = vec![
            TestCase {
                name: "test 1".to_string(),
                target: "page".to_string(),
                setup: None,
                action: "await page.goto('/')".to_string(),
                assertions: vec!["page).toHaveURL('/')".to_string()],
                teardown: None,
            },
        ];

        let result = template.render_suite("Login Flow", &tests);
        assert!(result.contains("import { test, expect } from '@playwright/test'"));
        assert!(result.contains("test.describe('Login Flow'"));
    }
}
