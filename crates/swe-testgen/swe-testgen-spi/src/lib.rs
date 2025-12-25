//! Service Provider Interface for SWE TestGen.
//!
//! This crate defines traits that providers implement.
//! Internal use only - depend on the facade crate instead.

use swe_testgen_common::{error::TestGenError, model::*};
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

// Supporting types
#[derive(Debug, Clone)]
pub struct SyntaxTree {
    pub root: Node,
    pub source: String,
}

#[derive(Debug, Clone)]
pub struct Node {
    pub kind: String,
    pub start: usize,
    pub end: usize,
    pub children: Vec<Node>,
}

#[derive(Debug, Clone)]
pub struct FunctionInfo {
    pub name: String,
    pub params: Vec<ParamInfo>,
    pub return_type: Option<String>,
    pub is_async: bool,
    pub is_exported: bool,
    pub start_line: usize,
    pub end_line: usize,
}

#[derive(Debug, Clone)]
pub struct ClassInfo {
    pub name: String,
    pub methods: Vec<FunctionInfo>,
    pub is_exported: bool,
}

#[derive(Debug, Clone)]
pub struct ParamInfo {
    pub name: String,
    pub type_annotation: Option<String>,
    pub is_optional: bool,
}

#[derive(Debug, Clone)]
pub struct GenerationContext {
    pub file_path: String,
    pub source_code: String,
    pub functions: Vec<FunctionInfo>,
    pub classes: Vec<ClassInfo>,
    pub test_type: TestType,
    pub coverage_target: u8,
    pub include_edge_cases: bool,
}

#[derive(Debug, Clone)]
pub struct TestCase {
    pub name: String,
    pub target: String,
    pub setup: Option<String>,
    pub action: String,
    pub assertions: Vec<String>,
    pub teardown: Option<String>,
}

// Code Analysis Types

/// Represents parsed code with detailed structural information
#[derive(Debug, Clone)]
pub struct ParsedCode {
    pub syntax_tree: SyntaxTree,
    pub language: String,
    pub file_path: String,
}

/// Structured representation of code elements extracted from parsing
#[derive(Debug, Clone)]
pub struct CodeStructure {
    pub functions: Vec<FunctionInfo>,
    pub classes: Vec<ClassInfo>,
    pub imports: Vec<ImportInfo>,
    pub exports: Vec<String>,
    pub language: String,
}

/// Represents a unit of code that can be tested
#[derive(Debug, Clone, PartialEq)]
pub struct TestableUnit {
    pub name: String,
    pub kind: TestableUnitKind,
    pub location: CodeLocation,
    pub signature: String,
    pub visibility: Visibility,
}

/// Type of testable unit
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestableUnitKind {
    Function,
    Method,
    Class,
    StaticMethod,
}

/// Visibility/access level of code elements
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    Public,
    Private,
    Protected,
    Internal,
}

/// Location information for code elements
#[derive(Debug, Clone, PartialEq)]
pub struct CodeLocation {
    pub file_path: String,
    pub start_line: usize,
    pub end_line: usize,
    pub start_column: usize,
    pub end_column: usize,
}

/// External dependency of a code unit
#[derive(Debug, Clone, PartialEq)]
pub struct Dependency {
    pub name: String,
    pub kind: DependencyKind,
    pub source: Option<String>,
}

/// Type of dependency
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DependencyKind {
    Import,
    FunctionCall,
    ClassInstantiation,
    GlobalVariable,
    ExternalModule,
}

/// Inferred behavioral characteristics of a code unit
#[derive(Debug, Clone, PartialEq)]
pub struct BehaviorHint {
    pub kind: BehaviorKind,
    pub description: String,
    pub confidence: f64,
}

/// Type of inferred behavior
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BehaviorKind {
    ReturnsValue,
    ThrowsException,
    HasSideEffects,
    ModifiesState,
    PerformsIO,
    IsAsync,
    IsPure,
    ValidatesInput,
    HandlesErrors,
}

/// Import statement information
#[derive(Debug, Clone, PartialEq)]
pub struct ImportInfo {
    pub module: String,
    pub items: Vec<String>,
    pub is_wildcard: bool,
}
