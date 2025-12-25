//! Test generator implementations.
//!
//! This module contains concrete implementations of the TestGenerator trait
//! for different test generation strategies.

use swe_testgen_common::{error::TestGenError, model::*};
use swe_testgen_spi::*;
use async_trait::async_trait;

/// Default test generator implementation
///
/// This generator creates template-based tests for functions and classes.
/// It generates basic test cases with arrange-act-assert structure.
pub struct DefaultTestGenerator;

impl DefaultTestGenerator {
    pub fn new() -> Self {
        Self
    }

    /// Generate test cases for functions
    fn generate_function_tests(&self, func: &FunctionInfo, context: &GenerationContext) -> Vec<TestCase> {
        let mut tests = vec![];

        // Basic happy path test
        let happy_test = TestCase {
            name: format!("test_{}_basic", func.name),
            target: func.name.clone(),
            setup: None,
            action: self.generate_function_call(func),
            assertions: vec![
                "expect(result).toBeDefined()".to_string(),
            ],
            teardown: None,
        };
        tests.push(happy_test);

        // Generate edge case tests if requested
        if context.include_edge_cases {
            // Null/undefined parameter test
            if !func.params.is_empty() {
                let null_test = TestCase {
                    name: format!("test_{}_with_null_params", func.name),
                    target: func.name.clone(),
                    setup: None,
                    action: self.generate_null_param_call(func),
                    assertions: vec![
                        "// Should handle null/undefined parameters appropriately".to_string(),
                    ],
                    teardown: None,
                };
                tests.push(null_test);
            }

            // Error handling test (for async functions)
            if func.is_async {
                let error_test = TestCase {
                    name: format!("test_{}_error_handling", func.name),
                    target: func.name.clone(),
                    setup: None,
                    action: format!("await expect({}()).rejects.toThrow()", func.name),
                    assertions: vec![
                        "// Should handle errors appropriately".to_string(),
                    ],
                    teardown: None,
                };
                tests.push(error_test);
            }
        }

        tests
    }

    /// Generate test cases for class methods
    fn generate_class_tests(&self, class: &ClassInfo, _context: &GenerationContext) -> Vec<TestCase> {
        let mut tests = vec![];

        // Constructor test
        let constructor_test = TestCase {
            name: format!("test_{}_constructor", class.name),
            target: class.name.clone(),
            setup: None,
            action: format!("const instance = new {}()", class.name),
            assertions: vec![
                "expect(instance).toBeDefined()".to_string(),
                format!("expect(instance).toBeInstanceOf({})", class.name),
            ],
            teardown: None,
        };
        tests.push(constructor_test);

        // Generate tests for each method
        for method in &class.methods {
            let method_test = TestCase {
                name: format!("test_{}_{}", class.name, method.name),
                target: format!("{}.{}", class.name, method.name),
                setup: Some(format!("const instance = new {}()", class.name)),
                action: format!("const result = instance.{}()", method.name),
                assertions: vec![
                    "expect(result).toBeDefined()".to_string(),
                ],
                teardown: None,
            };
            tests.push(method_test);
        }

        tests
    }

    /// Generate a function call with mock parameters
    fn generate_function_call(&self, func: &FunctionInfo) -> String {
        if func.params.is_empty() {
            format!("const result = {}()", func.name)
        } else {
            let params: Vec<String> = func.params.iter().map(|p| {
                match p.type_annotation.as_deref() {
                    Some("string") => "'test'".to_string(),
                    Some("number") => "42".to_string(),
                    Some("boolean") => "true".to_string(),
                    _ => "{}".to_string(),
                }
            }).collect();

            if func.is_async {
                format!("const result = await {}({})", func.name, params.join(", "))
            } else {
                format!("const result = {}({})", func.name, params.join(", "))
            }
        }
    }

    /// Generate a function call with null parameters
    fn generate_null_param_call(&self, func: &FunctionInfo) -> String {
        let params = vec!["null"; func.params.len()].join(", ");
        if func.is_async {
            format!("const result = await {}({})", func.name, params)
        } else {
            format!("const result = {}({})", func.name, params)
        }
    }
}

#[async_trait]
impl TestGenerator for DefaultTestGenerator {
    fn name(&self) -> &str {
        "default"
    }

    async fn generate(
        &self,
        context: &GenerationContext,
    ) -> Result<Vec<GeneratedTest>, TestGenError> {
        let mut generated_tests = Vec::new();

        // Generate tests for standalone functions
        for func in &context.functions {
            let test_cases = self.generate_function_tests(func, context);

            for test_case in test_cases {
                let is_edge = test_case.name.contains("null") || test_case.name.contains("error");
                generated_tests.push(GeneratedTest {
                    name: test_case.name.clone(),
                    test_type: context.test_type,
                    target: test_case.target.clone(),
                    code: self.render_test_case(&test_case),
                    is_edge_case: is_edge,
                });
            }
        }

        // Generate tests for classes and their methods
        for class in &context.classes {
            let test_cases = self.generate_class_tests(class, context);

            for test_case in test_cases {
                generated_tests.push(GeneratedTest {
                    name: test_case.name.clone(),
                    test_type: context.test_type,
                    target: test_case.target.clone(),
                    code: self.render_test_case(&test_case),
                    is_edge_case: false,
                });
            }
        }

        Ok(generated_tests)
    }
}

impl DefaultTestGenerator {
    /// Simple rendering of a test case (this will be replaced by template rendering)
    fn render_test_case(&self, test_case: &TestCase) -> String {
        let mut code = String::new();

        code.push_str(&format!("test('{}', () => {{\n", test_case.name));

        if let Some(setup) = &test_case.setup {
            code.push_str(&format!("  {}\n", setup));
        }

        code.push_str(&format!("  {}\n", test_case.action));

        for assertion in &test_case.assertions {
            code.push_str(&format!("  {}\n", assertion));
        }

        if let Some(teardown) = &test_case.teardown {
            code.push_str(&format!("  {}\n", teardown));
        }

        code.push_str("})");

        code
    }
}
