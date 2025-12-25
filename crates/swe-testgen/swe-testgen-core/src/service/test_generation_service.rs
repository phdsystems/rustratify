//! Test generation service implementation.
//!
//! This module contains the main orchestration logic for the test generation pipeline.
//! It coordinates parsing, analysis, generation, and template rendering.

use swe_testgen_api::*;
use swe_testgen_common::{error::TestGenError, model::*};
use swe_testgen_spi::*;
use async_trait::async_trait;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

/// Implementation of the test generation service.
///
/// This service orchestrates the complete test generation pipeline:
/// 1. Parse source code using language-specific parsers
/// 2. Analyze code structure (functions, classes, methods)
/// 3. Find coverage gaps (optional - if CoverageAnalyzer is integrated)
/// 4. Generate test cases using configured generator
/// 5. Render tests using framework-specific templates
///
/// # Architecture
///
/// The service uses a registry-based architecture for extensibility:
/// - `ParserRegistry`: Manages language-specific parsers
/// - `GeneratorRegistry`: Manages test generation strategies
/// - `TemplateRegistry`: Manages framework-specific templates
///
/// # Thread Safety
///
/// All registries are wrapped in `Arc` for shared, read-only access across threads.
/// The service itself is `Send + Sync` and can be safely shared.
pub struct TestGenerationServiceImpl {
    /// Registry of language parsers for source code analysis
    parsers: Arc<dyn ParserRegistry>,

    /// Registry of test generators for different strategies
    generators: Arc<dyn GeneratorRegistry>,

    /// Registry of framework templates for test rendering
    templates: Arc<dyn TemplateRegistry>,
}

impl TestGenerationServiceImpl {
    /// Create a new service with default registries.
    ///
    /// This constructor initializes the service with:
    /// - Default parser registry (supports languages based on enabled features)
    /// - Default generator registry (includes standard generation strategies)
    /// - Default template registry (includes common test frameworks)
    ///
    /// # Example
    ///
    /// ```no_run
    /// use swe_testgen_core::TestGenerationServiceImpl;
    ///
    /// let service = TestGenerationServiceImpl::new();
    /// ```
    pub fn new() -> Self {
        use crate::registry::*;

        Self {
            parsers: Arc::new(DefaultParserRegistry::new()),
            generators: Arc::new(DefaultGeneratorRegistry::new()),
            templates: Arc::new(DefaultTemplateRegistry::new()),
        }
    }

    /// Create a new service with custom registries.
    ///
    /// This allows injection of custom parsers, generators, or templates
    /// for testing or advanced use cases.
    ///
    /// # Arguments
    ///
    /// * `parsers` - Custom parser registry
    /// * `generators` - Custom generator registry
    /// * `templates` - Custom template registry
    ///
    /// # Example
    ///
    /// ```no_run
    /// use std::sync::Arc;
    /// use swe_testgen_core::{TestGenerationServiceImpl, DefaultParserRegistry, DefaultGeneratorRegistry, DefaultTemplateRegistry};
    ///
    /// let parsers = Arc::new(DefaultParserRegistry::new());
    /// let generators = Arc::new(DefaultGeneratorRegistry::new());
    /// let templates = Arc::new(DefaultTemplateRegistry::new());
    ///
    /// let service = TestGenerationServiceImpl::with_registries(parsers, generators, templates);
    /// ```
    pub fn with_registries(
        parsers: Arc<dyn ParserRegistry>,
        generators: Arc<dyn GeneratorRegistry>,
        templates: Arc<dyn TemplateRegistry>,
    ) -> Self {
        Self {
            parsers,
            generators,
            templates,
        }
    }

    /// Detect the programming language from file extension.
    ///
    /// # Arguments
    ///
    /// * `path` - File path to analyze
    ///
    /// # Returns
    ///
    /// The file extension as a string, or an error if no extension is found.
    fn detect_language(&self, path: &str) -> Result<String, TestGenError> {
        Path::new(path)
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_string())
            .ok_or_else(|| TestGenError::ParseError("No file extension found".into()))
    }

    /// Parse source code and extract structural information.
    ///
    /// # Arguments
    ///
    /// * `source` - Source code to parse
    /// * `ext` - File extension (used to select appropriate parser)
    ///
    /// # Returns
    ///
    /// A tuple of (SyntaxTree, LanguageParser reference) for further processing.
    fn parse_source(
        &self,
        source: &str,
        ext: &str,
    ) -> Result<(SyntaxTree, &dyn LanguageParser), TestGenError> {
        let parser = self
            .parsers
            .get_parser_for_extension(ext)
            .ok_or_else(|| TestGenError::UnsupportedLanguage(ext.into()))?;

        let tree = parser.parse(source)?;

        Ok((tree, parser))
    }

    /// Extract testable units (functions and classes) from parsed syntax tree.
    ///
    /// # Arguments
    ///
    /// * `parser` - Language parser that knows how to extract information
    /// * `tree` - Parsed syntax tree
    ///
    /// # Returns
    ///
    /// A tuple of (functions, classes) extracted from the source code.
    fn extract_testable_units(
        &self,
        parser: &dyn LanguageParser,
        tree: &SyntaxTree,
    ) -> (Vec<FunctionInfo>, Vec<ClassInfo>) {
        let functions = parser.extract_functions(tree);
        let classes = parser.extract_classes(tree);

        (functions, classes)
    }

    /// Filter testable units based on request criteria.
    ///
    /// If specific functions are requested, only those are included.
    /// Otherwise, all extracted units are used.
    ///
    /// # Arguments
    ///
    /// * `functions` - All extracted functions
    /// * `classes` - All extracted classes
    /// * `requested_functions` - Optional list of specific function names to test
    ///
    /// # Returns
    ///
    /// Filtered tuple of (functions, classes).
    fn filter_testable_units(
        &self,
        functions: Vec<FunctionInfo>,
        classes: Vec<ClassInfo>,
        requested_functions: &Option<Vec<String>>,
    ) -> (Vec<FunctionInfo>, Vec<ClassInfo>) {
        if let Some(requested) = requested_functions {
            let filtered_functions: Vec<FunctionInfo> = functions
                .into_iter()
                .filter(|f| requested.contains(&f.name))
                .collect();

            // Note: For simplicity, we don't filter class methods here.
            // A more sophisticated implementation could filter specific methods.
            (filtered_functions, classes)
        } else {
            (functions, classes)
        }
    }

    /// Build generation context from parsed information.
    ///
    /// # Arguments
    ///
    /// * `request` - Original generation request
    /// * `source` - Source code
    /// * `functions` - Extracted functions
    /// * `classes` - Extracted classes
    ///
    /// # Returns
    ///
    /// A `GenerationContext` with all necessary information for test generation.
    fn build_context(
        &self,
        request: &GenerateTestsRequest,
        source: String,
        functions: Vec<FunctionInfo>,
        classes: Vec<ClassInfo>,
    ) -> GenerationContext {
        GenerationContext {
            file_path: request.path.clone(),
            source_code: source,
            functions,
            classes,
            test_type: request.test_type,
            coverage_target: request.coverage_target.unwrap_or(80),
            include_edge_cases: request.include_edge_cases,
        }
    }

    /// Generate tests using the configured generator.
    ///
    /// # Arguments
    ///
    /// * `context` - Generation context with all necessary information
    ///
    /// # Returns
    ///
    /// A vector of generated tests.
    async fn generate_tests_internal(
        &self,
        context: &GenerationContext,
    ) -> Result<Vec<GeneratedTest>, TestGenError> {
        let generator = self.generators.default_generator();
        generator.generate(context).await
    }

    /// Calculate estimated coverage based on generated tests.
    ///
    /// This is a simple heuristic that estimates coverage based on:
    /// - Number of functions covered
    /// - Number of test cases per function
    /// - Presence of edge case tests
    ///
    /// # Arguments
    ///
    /// * `tests` - Generated tests
    /// * `total_functions` - Total number of functions in the source
    /// * `total_classes` - Total number of classes in the source
    ///
    /// # Returns
    ///
    /// Estimated coverage as a percentage (0.0 - 100.0).
    fn estimate_coverage(
        &self,
        tests: &[GeneratedTest],
        total_functions: usize,
        total_classes: usize,
    ) -> f64 {
        if total_functions == 0 && total_classes == 0 {
            return 0.0;
        }

        // Count unique targets (functions/methods) covered
        let mut covered_targets = std::collections::HashSet::new();
        let mut edge_case_count = 0;

        for test in tests {
            covered_targets.insert(test.target.clone());
            if test.is_edge_case {
                edge_case_count += 1;
            }
        }

        let total_units = total_functions + total_classes;
        let coverage_ratio = covered_targets.len() as f64 / total_units as f64;

        // Base coverage from covered units
        let mut estimated_coverage = coverage_ratio * 100.0;

        // Bonus for edge cases (up to 10% additional coverage)
        let edge_case_bonus = (edge_case_count as f64 / tests.len() as f64) * 10.0;
        estimated_coverage = (estimated_coverage + edge_case_bonus).min(100.0);

        estimated_coverage
    }

    /// Build the final response with generation results.
    ///
    /// # Arguments
    ///
    /// * `tests` - Generated tests
    /// * `request` - Original request
    /// * `duration` - Time taken for generation
    /// * `total_functions` - Total number of functions analyzed
    /// * `total_classes` - Total number of classes analyzed
    ///
    /// # Returns
    ///
    /// A complete `GenerateTestsResponse`.
    fn build_response(
        &self,
        tests: Vec<GeneratedTest>,
        request: &GenerateTestsRequest,
        duration: std::time::Duration,
        total_functions: usize,
        total_classes: usize,
    ) -> GenerateTestsResponse {
        let test_count = tests.len();
        let edge_case_count = tests.iter().filter(|t| t.is_edge_case).count();
        let estimated_coverage = self.estimate_coverage(&tests, total_functions, total_classes);

        let summary = if edge_case_count > 0 {
            format!(
                "Generated {} tests ({} edge cases) for {} - Estimated coverage: {:.1}%",
                test_count, edge_case_count, request.path, estimated_coverage
            )
        } else {
            format!(
                "Generated {} tests for {} - Estimated coverage: {:.1}%",
                test_count, request.path, estimated_coverage
            )
        };

        GenerateTestsResponse {
            success: true,
            summary,
            tests,
            estimated_coverage,
            duration_ms: duration.as_millis() as u64,
        }
    }
}

impl Default for TestGenerationServiceImpl {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl TestGenerationService for TestGenerationServiceImpl {
    /// Generate tests for a source file.
    ///
    /// This is the main entry point for test generation. It orchestrates the complete pipeline:
    ///
    /// 1. **Language Detection**: Identifies the programming language from file extension
    /// 2. **Source Parsing**: Reads and parses the source code using the appropriate parser
    /// 3. **Structure Extraction**: Extracts functions, classes, and methods
    /// 4. **Filtering**: Applies any filters (specific functions, etc.)
    /// 5. **Context Building**: Creates a generation context with all necessary information
    /// 6. **Test Generation**: Generates test cases using the configured strategy
    /// 7. **Coverage Estimation**: Calculates estimated code coverage
    /// 8. **Response Building**: Packages everything into a response
    ///
    /// # Arguments
    ///
    /// * `request` - Configuration for test generation including:
    ///   - `path`: Path to the source file
    ///   - `test_type`: Type of tests to generate (Unit, Integration, E2E, Performance)
    ///   - `coverage_target`: Optional target coverage percentage (default: 80%)
    ///   - `functions`: Optional list of specific functions to test
    ///   - `include_edge_cases`: Whether to generate edge case tests
    ///
    /// # Returns
    ///
    /// A `GenerateTestsResponse` containing:
    /// - Generated test code
    /// - Summary of generation
    /// - Estimated coverage
    /// - Generation duration
    ///
    /// # Errors
    ///
    /// Returns `TestGenError` if:
    /// - File cannot be read
    /// - Language is not supported
    /// - Parsing fails
    /// - Generation fails
    ///
    /// # Example
    ///
    /// ```no_run
    /// use swe_testgen_api::TestGenerationService;
    /// use swe_testgen_core::TestGenerationServiceImpl;
    /// use swe_testgen_common::model::{GenerateTestsRequest, TestType};
    ///
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let service = TestGenerationServiceImpl::new();
    ///
    /// let request = GenerateTestsRequest {
    ///     path: "src/lib.rs".to_string(),
    ///     test_type: TestType::Unit,
    ///     coverage_target: Some(90),
    ///     functions: None,
    ///     include_edge_cases: true,
    /// };
    ///
    /// let response = service.generate_tests(request).await?;
    /// println!("Generated {} tests", response.tests.len());
    /// # Ok(())
    /// # }
    /// ```
    async fn generate_tests(
        &self,
        request: GenerateTestsRequest,
    ) -> Result<GenerateTestsResponse, TestGenError> {
        let start = Instant::now();

        // Step 1: Detect language from file extension
        let ext = self.detect_language(&request.path)?;

        // Step 2: Read source code
        let source = std::fs::read_to_string(&request.path)?;

        // Step 3: Parse source code
        let (tree, parser) = self.parse_source(&source, &ext)?;

        // Step 4: Extract testable units
        let (functions, classes) = self.extract_testable_units(parser, &tree);
        let total_functions = functions.len();
        let total_classes = classes.len();

        // Step 5: Filter based on request
        let (filtered_functions, filtered_classes) =
            self.filter_testable_units(functions, classes, &request.functions);

        // Step 6: Build generation context
        let context = self.build_context(&request, source, filtered_functions, filtered_classes);

        // Step 7: Generate tests
        let tests = self.generate_tests_internal(&context).await?;

        // Step 8: Build response
        let duration = start.elapsed();
        let response = self.build_response(tests, &request, duration, total_functions, total_classes);

        Ok(response)
    }

    /// List all supported programming languages.
    ///
    /// The supported languages depend on which features are enabled in the build.
    /// By default, TypeScript and Python are included.
    ///
    /// # Returns
    ///
    /// A vector of language identifiers (e.g., "typescript", "python", "rust").
    fn supported_languages(&self) -> Vec<String> {
        self.parsers
            .languages()
            .iter()
            .map(|s| s.to_string())
            .collect()
    }

    /// List all supported test frameworks.
    ///
    /// Returns information about available test frameworks, including:
    /// - Framework name (e.g., "jest", "pytest")
    /// - Target language (e.g., "typescript", "python")
    /// - Brief description
    ///
    /// # Returns
    ///
    /// A vector of `FrameworkInfo` describing each available framework.
    fn supported_frameworks(&self) -> Vec<FrameworkInfo> {
        let mut frameworks = Vec::new();

        // Known frameworks with their metadata
        // This list should match what's registered in the template registry
        let known_frameworks = vec![
            ("jest", "typescript", "Jest testing framework for TypeScript/JavaScript"),
            ("vitest", "typescript", "Vitest testing framework for TypeScript/JavaScript"),
            ("playwright", "typescript", "Playwright E2E testing framework"),
            ("pytest", "python", "pytest testing framework for Python"),
            ("rust-test", "rust", "Built-in Rust testing framework"),
            ("junit", "java", "JUnit 5 testing framework for Java"),
            ("mockito", "java", "Mockito + JUnit 5 testing framework for Java"),
        ];

        for (framework, language, description) in known_frameworks {
            // Only include if the template is actually registered
            if self.templates.get_template(framework, language).is_some() {
                frameworks.push(FrameworkInfo {
                    name: framework.to_string(),
                    language: language.to_string(),
                    description: description.to_string(),
                });
            }
        }

        frameworks
    }

    /// Analyze a file without generating tests.
    ///
    /// This performs code analysis to extract structural information without
    /// generating tests. Useful for:
    /// - Understanding code structure
    /// - Estimating test generation effort
    /// - Identifying testable units
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the source file to analyze
    ///
    /// # Returns
    ///
    /// An `AnalysisResult` containing:
    /// - File path
    /// - Detected language
    /// - Extracted functions
    /// - Extracted classes
    /// - Lines of code
    /// - Complexity score (TODO: implement)
    ///
    /// # Errors
    ///
    /// Returns `TestGenError` if:
    /// - File cannot be read
    /// - Language is not supported
    /// - Parsing fails
    async fn analyze(&self, path: &str) -> Result<AnalysisResult, TestGenError> {
        // Detect language
        let ext = self.detect_language(path)?;

        // Read source
        let source = std::fs::read_to_string(path)?;

        // Parse
        let (tree, parser) = self.parse_source(&source, &ext)?;

        // Extract information
        let (functions, classes) = self.extract_testable_units(parser, &tree);

        // Count lines of code (non-empty, non-comment)
        let lines_of_code = source.lines().filter(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty() && !trimmed.starts_with("//") && !trimmed.starts_with('#')
        }).count();

        // Calculate complexity score using a heuristic based on:
        // - Number of functions/methods (higher = more complex)
        // - Average number of parameters (higher = more complex)
        // - Lines of code per function (higher = more complex)
        let total_functions = functions.len() + classes.iter().map(|c| c.methods.len()).sum::<usize>();
        let total_params: usize = functions.iter().map(|f| f.params.len()).sum::<usize>()
            + classes.iter().flat_map(|c| c.methods.iter()).map(|m| m.params.len()).sum::<usize>();

        let complexity_score = if total_functions > 0 {
            let avg_params = total_params as f64 / total_functions as f64;
            let avg_lines_per_fn = lines_of_code as f64 / total_functions as f64;
            // Score: function count + param complexity + size complexity
            (total_functions as f64 * 0.5) + (avg_params * 2.0) + (avg_lines_per_fn * 0.1)
        } else {
            // No functions - base complexity on lines of code only
            lines_of_code as f64 * 0.05
        };

        Ok(AnalysisResult {
            file_path: path.to_string(),
            language: parser.language().to_string(),
            functions: functions.iter().map(|f| FunctionInfo {
                name: f.name.clone(),
                params: f.params.clone(),
                return_type: f.return_type.clone(),
                is_async: f.is_async,
                is_exported: f.is_exported,
                start_line: f.start_line,
                end_line: f.end_line,
            }).collect(),
            classes: classes.iter().map(|c| ClassInfo {
                name: c.name.clone(),
                methods: c.methods.clone(),
                is_exported: c.is_exported,
            }).collect(),
            lines_of_code,
            complexity_score,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use swe_testgen_common::model::TestType;

    #[test]
    fn test_service_creation() {
        let service = TestGenerationServiceImpl::new();
        let languages = service.supported_languages();

        // Should have at least one language (based on default features)
        assert!(!languages.is_empty());
    }

    #[test]
    fn test_service_default() {
        let service = TestGenerationServiceImpl::default();
        let languages = service.supported_languages();

        assert!(!languages.is_empty());
    }

    #[test]
    fn test_detect_language_success() {
        let service = TestGenerationServiceImpl::new();

        let ext = service.detect_language("src/lib.rs");
        assert!(ext.is_ok());
        assert_eq!(ext.unwrap(), "rs");
    }

    #[test]
    fn test_detect_language_failure() {
        let service = TestGenerationServiceImpl::new();

        let ext = service.detect_language("no_extension");
        assert!(ext.is_err());
    }

    #[test]
    fn test_supported_frameworks() {
        let service = TestGenerationServiceImpl::new();
        let frameworks = service.supported_frameworks();

        // Should have at least one framework
        assert!(!frameworks.is_empty());

        // Each framework should have required fields
        for framework in frameworks {
            assert!(!framework.name.is_empty());
            assert!(!framework.language.is_empty());
            assert!(!framework.description.is_empty());
        }
    }

    #[test]
    fn test_estimate_coverage_empty() {
        let service = TestGenerationServiceImpl::new();
        let coverage = service.estimate_coverage(&[], 0, 0);
        assert_eq!(coverage, 0.0);
    }

    #[test]
    fn test_estimate_coverage_full() {
        let service = TestGenerationServiceImpl::new();

        let tests = vec![
            GeneratedTest {
                name: "test_func1".to_string(),
                test_type: TestType::Unit,
                target: "func1".to_string(),
                code: "// test code".to_string(),
                is_edge_case: false,
            },
            GeneratedTest {
                name: "test_func2".to_string(),
                test_type: TestType::Unit,
                target: "func2".to_string(),
                code: "// test code".to_string(),
                is_edge_case: true,
            },
        ];

        let coverage = service.estimate_coverage(&tests, 2, 0);

        // Should be 100% (capped) since we cover all 2 functions
        // Edge case bonus would push it higher but it's capped at 100%
        assert_eq!(coverage, 100.0);
    }

    #[test]
    fn test_filter_testable_units_no_filter() {
        let service = TestGenerationServiceImpl::new();

        let functions = vec![
            FunctionInfo {
                name: "func1".to_string(),
                params: vec![],
                return_type: None,
                is_async: false,
                is_exported: true,
                start_line: 1,
                end_line: 5,
            },
            FunctionInfo {
                name: "func2".to_string(),
                params: vec![],
                return_type: None,
                is_async: false,
                is_exported: true,
                start_line: 6,
                end_line: 10,
            },
        ];

        let classes = vec![];

        let (filtered_funcs, filtered_classes) =
            service.filter_testable_units(functions.clone(), classes.clone(), &None);

        assert_eq!(filtered_funcs.len(), 2);
        assert_eq!(filtered_classes.len(), 0);
    }

    #[test]
    fn test_filter_testable_units_with_filter() {
        let service = TestGenerationServiceImpl::new();

        let functions = vec![
            FunctionInfo {
                name: "func1".to_string(),
                params: vec![],
                return_type: None,
                is_async: false,
                is_exported: true,
                start_line: 1,
                end_line: 5,
            },
            FunctionInfo {
                name: "func2".to_string(),
                params: vec![],
                return_type: None,
                is_async: false,
                is_exported: true,
                start_line: 6,
                end_line: 10,
            },
        ];

        let classes = vec![];
        let requested = Some(vec!["func1".to_string()]);

        let (filtered_funcs, filtered_classes) =
            service.filter_testable_units(functions, classes, &requested);

        assert_eq!(filtered_funcs.len(), 1);
        assert_eq!(filtered_funcs[0].name, "func1");
        assert_eq!(filtered_classes.len(), 0);
    }

    #[test]
    fn test_build_context() {
        let service = TestGenerationServiceImpl::new();

        let request = GenerateTestsRequest {
            path: "test.ts".to_string(),
            test_type: TestType::Unit,
            coverage_target: Some(85),
            functions: None,
            include_edge_cases: true,
        };

        let functions = vec![];
        let classes = vec![];
        let source = "function test() {}".to_string();

        let context = service.build_context(&request, source.clone(), functions, classes);

        assert_eq!(context.file_path, "test.ts");
        assert_eq!(context.source_code, source);
        assert_eq!(context.test_type, TestType::Unit);
        assert_eq!(context.coverage_target, 85);
        assert!(context.include_edge_cases);
    }

    #[test]
    fn test_build_context_default_coverage() {
        let service = TestGenerationServiceImpl::new();

        let request = GenerateTestsRequest {
            path: "test.ts".to_string(),
            test_type: TestType::Integration,
            coverage_target: None, // Should default to 80
            functions: None,
            include_edge_cases: false,
        };

        let context = service.build_context(&request, String::new(), vec![], vec![]);

        assert_eq!(context.coverage_target, 80);
    }

    // Note: Full integration tests require actual files and are better suited for integration test suite
    // The tests above cover the core logic and error handling paths
}
