//! Internal API contracts for SWE TestGen.
//!
//! This crate defines the service interfaces used by the facade.
//! Following the SEA pattern, API contains service trait definitions
//! and re-exports core types from SPI for convenience.
//!
//! Internal use only - depend on the facade crate instead.

use async_trait::async_trait;

// Re-export everything from SPI for convenience
pub use swe_testgen_spi::*;

/// Main service interface for test generation
#[async_trait]
pub trait TestGenerationService: Send + Sync {
    /// Generate tests for a file
    async fn generate_tests(
        &self,
        request: GenerateTestsRequest,
    ) -> Result<GenerateTestsResponse, TestGenError>;

    /// List supported programming languages
    fn supported_languages(&self) -> Vec<String>;

    /// List supported test frameworks
    fn supported_frameworks(&self) -> Vec<FrameworkInfo>;

    /// Analyze a file without generating tests
    async fn analyze(&self, path: &str) -> Result<AnalysisResult, TestGenError>;
}

/// Registry for language parsers
pub trait ParserRegistry: Send + Sync {
    /// Get parser for a language
    fn get_parser(&self, language: &str) -> Option<&dyn LanguageParser>;

    /// Get parser by file extension
    fn get_parser_for_extension(&self, ext: &str) -> Option<&dyn LanguageParser>;

    /// Register a new parser
    fn register(&mut self, parser: Box<dyn LanguageParser>);

    /// List all registered languages
    fn languages(&self) -> Vec<&str>;
}

/// Registry for test generators
pub trait GeneratorRegistry: Send + Sync {
    /// Get generator by name
    fn get_generator(&self, name: &str) -> Option<&dyn TestGenerator>;

    /// Get the default generator
    fn default_generator(&self) -> &dyn TestGenerator;

    /// Register a new generator
    fn register(&mut self, generator: Box<dyn TestGenerator>);
}

/// Registry for framework templates
pub trait TemplateRegistry: Send + Sync {
    /// Get template for framework and language
    fn get_template(&self, framework: &str, language: &str) -> Option<&dyn FrameworkTemplate>;

    /// List available frameworks for a language
    fn frameworks_for_language(&self, language: &str) -> Vec<&str>;

    /// Register a new template
    fn register(&mut self, template: Box<dyn FrameworkTemplate>);
}

// Response types specific to the service layer

#[derive(Debug, Clone)]
pub struct GenerateTestsResponse {
    pub success: bool,
    pub summary: String,
    pub tests: Vec<GeneratedTest>,
    pub estimated_coverage: f64,
    pub duration_ms: u64,
}

#[derive(Debug, Clone)]
pub struct FrameworkInfo {
    pub name: String,
    pub language: String,
    pub description: String,
}

#[derive(Debug, Clone)]
pub struct AnalysisResult {
    pub file_path: String,
    pub language: String,
    pub functions: Vec<FunctionInfo>,
    pub classes: Vec<ClassInfo>,
    pub lines_of_code: usize,
    pub complexity_score: f64,
}
