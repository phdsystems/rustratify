//! Provider traits for SWE TestGen.
//!
//! These traits define the interfaces that providers implement.

use crate::errors::TestGenError;
use crate::models::*;
use async_trait::async_trait;

/// Trait for language parsers
///
/// Implement this trait to add support for a new programming language.
#[async_trait]
pub trait LanguageParser: Send + Sync {
    /// Returns the language identifier (e.g., "typescript", "python")
    fn language(&self) -> &str;

    /// Returns supported file extensions
    fn extensions(&self) -> &[&str];

    /// Parse source code into a syntax tree
    fn parse(&self, source: &str) -> Result<SyntaxTree, TestGenError>;

    /// Extract function information from parsed tree
    fn extract_functions(&self, tree: &SyntaxTree) -> Vec<FunctionInfo>;

    /// Extract class information from parsed tree
    fn extract_classes(&self, tree: &SyntaxTree) -> Vec<ClassInfo>;
}

/// Trait for test generators
///
/// Implement this trait to add a new test generation strategy.
#[async_trait]
pub trait TestGenerator: Send + Sync {
    /// Returns the generator name
    fn name(&self) -> &str;

    /// Generate tests for the given context
    async fn generate(
        &self,
        context: &GenerationContext,
    ) -> Result<Vec<GeneratedTest>, TestGenError>;
}

/// Trait for test framework templates
pub trait FrameworkTemplate: Send + Sync {
    /// Returns the framework name (e.g., "jest", "pytest")
    fn framework(&self) -> &str;

    /// Returns the target language
    fn language(&self) -> &str;

    /// Render a test case using this framework's template
    fn render_test(&self, test_case: &TestCase) -> String;

    /// Render a complete test suite
    fn render_suite(&self, name: &str, tests: &[TestCase]) -> String;
}
