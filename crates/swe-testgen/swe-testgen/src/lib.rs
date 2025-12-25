//! # SWE TestGen
//!
//! "From code to coverage, automatically"
//!
//! AI-powered test generation for multiple programming languages.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use swe_testgen::{TestGen, TestType};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), swe_testgen::TestGenError> {
//!     // Simple usage
//!     let tests = TestGen::generate("src/lib.rs").await?;
//!
//!     // With configuration
//!     let tests = TestGen::builder("src/lib.rs")
//!         .test_type(TestType::Unit)
//!         .coverage_target(80)
//!         .include_edge_cases(true)
//!         .generate()
//!         .await?;
//!
//!     for test in tests.tests {
//!         println!("Generated: {}", test.name);
//!         println!("{}", test.code);
//!     }
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Supported Languages
//!
//! - TypeScript/JavaScript (via tree-sitter)
//! - Python (via tree-sitter)
//! - Rust (via tree-sitter)
//!
//! ## Supported Frameworks
//!
//! - Jest / Vitest (TypeScript/JavaScript)
//! - Playwright (E2E)
//! - pytest (Python)
//! - Rust built-in tests

// ============================================================
// Public re-exports from common (types consumers need)
// ============================================================
pub use swe_testgen_common::error::TestGenError;
pub use swe_testgen_common::model::{GeneratedTest, GenerateTestsRequest, TestType};

// Re-export response type from API
pub use swe_testgen_api::GenerateTestsResponse;

// ============================================================
// Internal imports (not re-exported)
// ============================================================
use swe_testgen_api::TestGenerationService;
use swe_testgen_core::TestGenerationServiceImpl;

// ============================================================
// Facade: Main entry point
// ============================================================

/// Main entry point for SWE TestGen.
///
/// Provides a simple, opinionated API for generating tests.
pub struct TestGen;

impl TestGen {
    /// Generate tests for a file with default settings.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use swe_testgen::TestGen;
    /// # async fn example() -> Result<(), swe_testgen::TestGenError> {
    /// let response = TestGen::generate("src/main.rs").await?;
    /// println!("Generated {} tests", response.tests.len());
    /// # Ok(())
    /// # }
    /// ```
    pub async fn generate(path: &str) -> Result<GenerateTestsResponse, TestGenError> {
        Self::builder(path).generate().await
    }

    /// Create a builder for customized test generation.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use swe_testgen::{TestGen, TestType};
    /// # async fn example() -> Result<(), swe_testgen::TestGenError> {
    /// let response = TestGen::builder("src/lib.rs")
    ///     .test_type(TestType::Unit)
    ///     .coverage_target(90)
    ///     .include_edge_cases(true)
    ///     .generate()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn builder(path: &str) -> TestGenBuilder {
        TestGenBuilder::new(path)
    }

    /// Get the underlying service for advanced usage.
    ///
    /// Most users should use `generate()` or `builder()` instead.
    pub fn service() -> impl TestGenerationService {
        TestGenerationServiceImpl::new()
    }

    /// List supported programming languages.
    pub fn supported_languages() -> Vec<String> {
        TestGenerationServiceImpl::new().supported_languages()
    }
}

// ============================================================
// Builder: Fluent configuration
// ============================================================

/// Builder for configuring test generation.
pub struct TestGenBuilder {
    path: String,
    test_type: TestType,
    coverage_target: Option<u8>,
    functions: Option<Vec<String>>,
    include_edge_cases: bool,
}

impl TestGenBuilder {
    fn new(path: &str) -> Self {
        Self {
            path: path.to_string(),
            test_type: TestType::Unit,
            coverage_target: None,
            functions: None,
            include_edge_cases: false,
        }
    }

    /// Set the type of tests to generate.
    pub fn test_type(mut self, test_type: TestType) -> Self {
        self.test_type = test_type;
        self
    }

    /// Set the target code coverage percentage (0-100).
    pub fn coverage_target(mut self, target: u8) -> Self {
        self.coverage_target = Some(target.min(100));
        self
    }

    /// Generate tests only for specific functions.
    pub fn functions(mut self, functions: Vec<String>) -> Self {
        self.functions = Some(functions);
        self
    }

    /// Include edge case tests.
    pub fn include_edge_cases(mut self, include: bool) -> Self {
        self.include_edge_cases = include;
        self
    }

    /// Execute the test generation.
    pub async fn generate(self) -> Result<GenerateTestsResponse, TestGenError> {
        let service = TestGenerationServiceImpl::new();
        let request = GenerateTestsRequest {
            path: self.path,
            test_type: self.test_type,
            coverage_target: self.coverage_target,
            functions: self.functions,
            include_edge_cases: self.include_edge_cases,
        };
        service.generate_tests(request).await
    }
}
