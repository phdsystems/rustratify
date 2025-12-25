# SEA Pattern Adaptation for Rust

## Overview

This document describes how to implement the **Stratified Encapsulation Architecture (SEA)** pattern in Rust for **SWE TestGen** - the AI-powered test generation engine in SWE Studio.

> **SWE TestGen:** "From code to coverage, automatically"

For the original SEA pattern specification, see: [SEA Pattern Research Paper](../../../../../../swe-framework/adentic-se/llm/llm-provider/doc/papers/sea-pattern-research-paper.md)

For branding guidelines, see: [SWE TestGen Branding](./branding.md)

## SEA Pattern Summary

The SEA pattern defines:
- **Three module types**: Standalone, Specialized Domain, Pure Aggregator
- **Five-layer structure**: common, spi, api, core, facade
- **Consumer isolation**: Only the facade layer is accessible to external consumers

## Rust vs Java JPMS Comparison

| Feature | Java JPMS | Rust |
|---------|-----------|------|
| Module unit | `module-info.java` | Crate (`Cargo.toml`) |
| Qualified exports | `exports pkg to module1, module2` | Not directly supported |
| Visibility levels | `public`, `protected`, `package-private` | `pub`, `pub(crate)`, `pub(super)`, `pub(in path)`, private |
| Provider mechanism | `ServiceLoader` | Trait objects, feature flags, `inventory` crate |
| Re-exports | `requires transitive` | `pub use` |
| Build system | Maven/Gradle modules | Cargo workspace |

## SEA to Rust Mapping

### Module Type Mapping

| SEA Type | Java | Rust |
|----------|------|------|
| Standalone Module | Single Maven module | Single crate |
| Specialized Domain | 5 Maven modules + parent POM | 5 crates + workspace |
| Pure Aggregator | Parent POM only | Workspace `Cargo.toml` |

### Five-Layer Rust Implementation

```
crates/
├── swe-testgen/                   # Workspace (Pure Aggregator)
│   ├── Cargo.toml                 # Workspace definition
│   ├── swe-testgen-common/        # Layer 1: Common
│   ├── swe-testgen-spi/           # Layer 2: SPI
│   ├── swe-testgen-api/           # Layer 3: API
│   ├── swe-testgen-core/          # Layer 4: Core
│   └── swe-testgen/               # Layer 5: Facade
```

### Dependency Flow (Same as SEA)

```
        Facade
          │
    ┌─────┴─────┐
    │           │
   API        Core ──▶ SPI
    │           │       │
    └─────┬─────┘       │
          │             │
        Common ◀────────┘
```

## Layer Implementation Details

### Layer 1: Common (Foundation)

**Responsibility:** Shared data structures, domain models, exceptions, and constants.

**Rust Implementation:**
```rust
// swe-testgen-common/src/lib.rs

//! Common types for SWE TestGen.
//!
//! This crate contains shared data structures used across all layers.

pub mod model {
    use serde::{Deserialize, Serialize};

    /// Configuration for test generation
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct GenerateTestsRequest {
        pub path: String,
        pub test_type: TestType,
        pub coverage_target: Option<u8>,
        pub functions: Option<Vec<String>>,
        pub include_edge_cases: bool,
    }

    /// Generated test result
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct GeneratedTest {
        pub name: String,
        pub test_type: TestType,
        pub target: String,
        pub code: String,
        pub is_edge_case: bool,
    }

    #[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
    pub enum TestType {
        Unit,
        Integration,
        E2E,
        Performance,
    }
}

pub mod error {
    use thiserror::Error;

    #[derive(Error, Debug)]
    pub enum TestGenError {
        #[error("Parse error: {0}")]
        ParseError(String),

        #[error("Generation failed: {0}")]
        GenerationError(String),

        #[error("Unsupported language: {0}")]
        UnsupportedLanguage(String),

        #[error("IO error: {0}")]
        IoError(#[from] std::io::Error),
    }
}
```

**Cargo.toml:**
```toml
[package]
name = "swe-testgen-common"
version = "0.1.0"
edition = "2021"

# Mark as internal (documentation)
[package.metadata]
internal = true

[dependencies]
serde = { version = "1.0", features = ["derive"] }
thiserror = "2.0"
```

### Layer 2: SPI (Service Provider Interface)

**Responsibility:** Extension points for plugin providers. Defines contracts that implementations fulfill.

**Rust Implementation:**
```rust
// swe-testgen-spi/src/lib.rs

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
```

**Cargo.toml:**
```toml
[package]
name = "swe-testgen-spi"
version = "0.1.0"
edition = "2021"

[package.metadata]
internal = true

[dependencies]
swe-testgen-common = { path = "../swe-testgen-common" }
async-trait = "0.1"
```

### Layer 3: API (Internal Contracts)

**Responsibility:** Defines operations available within the system. Acts as the contract between core and facade.

**Rust Implementation:**
```rust
// swe-testgen-api/src/lib.rs

//! Internal API contracts for SWE TestGen.
//!
//! This crate defines the service interfaces used by the facade.
//! Internal use only - depend on the facade crate instead.

use swe_testgen_common::{error::TestGenError, model::*};
use swe_testgen_spi::*;
use async_trait::async_trait;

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

// Response types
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
```

**Cargo.toml:**
```toml
[package]
name = "swe-testgen-api"
version = "0.1.0"
edition = "2021"

[package.metadata]
internal = true

[dependencies]
swe-testgen-common = { path = "../swe-testgen-common" }
swe-testgen-spi = { path = "../swe-testgen-spi" }
async-trait = "0.1"
```

### Layer 4: Core (Implementation)

**Responsibility:** Implementation of all interfaces. Contains the majority of the codebase. **Exports nothing to consumers.**

**Rust Implementation:**
```rust
// swe-testgen-core/src/lib.rs

//! Core implementation for SWE TestGen.
//!
//! This crate contains all implementations and is NOT meant for direct consumption.
//! All types are pub(crate) or only exposed to the facade.

#![doc(hidden)]  // Hide from documentation

use swe_testgen_api::*;
use swe_testgen_common::{error::TestGenError, model::*};
use swe_testgen_spi::*;

// Internal modules - not exposed
mod parsers;
mod generators;
mod templates;
mod registry;

// Re-export only what the facade needs (crate-level visibility simulation)
// In a real scenario, these would be pub but only the facade depends on core
pub use registry::{DefaultParserRegistry, DefaultGeneratorRegistry, DefaultTemplateRegistry};
pub use service::TestGenerationServiceImpl;

mod service {
    use super::*;
    use async_trait::async_trait;
    use std::sync::Arc;
    use std::time::Instant;

    pub struct TestGenerationServiceImpl {
        parsers: Arc<dyn ParserRegistry>,
        generators: Arc<dyn GeneratorRegistry>,
        templates: Arc<dyn TemplateRegistry>,
    }

    impl TestGenerationServiceImpl {
        pub fn new() -> Self {
            Self {
                parsers: Arc::new(DefaultParserRegistry::new()),
                generators: Arc::new(DefaultGeneratorRegistry::new()),
                templates: Arc::new(DefaultTemplateRegistry::new()),
            }
        }

        pub fn with_registries(
            parsers: Arc<dyn ParserRegistry>,
            generators: Arc<dyn GeneratorRegistry>,
            templates: Arc<dyn TemplateRegistry>,
        ) -> Self {
            Self { parsers, generators, templates }
        }
    }

    #[async_trait]
    impl TestGenerationService for TestGenerationServiceImpl {
        async fn generate_tests(
            &self,
            request: GenerateTestsRequest,
        ) -> Result<GenerateTestsResponse, TestGenError> {
            let start = Instant::now();

            // 1. Detect language from file extension
            let ext = std::path::Path::new(&request.path)
                .extension()
                .and_then(|e| e.to_str())
                .ok_or_else(|| TestGenError::ParseError("No file extension".into()))?;

            // 2. Get appropriate parser
            let parser = self.parsers
                .get_parser_for_extension(ext)
                .ok_or_else(|| TestGenError::UnsupportedLanguage(ext.into()))?;

            // 3. Read and parse source code
            let source = std::fs::read_to_string(&request.path)?;
            let tree = parser.parse(&source)?;

            // 4. Extract testable units
            let functions = parser.extract_functions(&tree);
            let classes = parser.extract_classes(&tree);

            // 5. Build generation context
            let context = GenerationContext {
                file_path: request.path.clone(),
                source_code: source,
                functions,
                classes,
                test_type: request.test_type,
                coverage_target: request.coverage_target.unwrap_or(80),
                include_edge_cases: request.include_edge_cases,
            };

            // 6. Generate tests
            let generator = self.generators.default_generator();
            let tests = generator.generate(&context).await?;

            let duration = start.elapsed();

            Ok(GenerateTestsResponse {
                success: true,
                summary: format!("Generated {} tests for {}", tests.len(), request.path),
                tests,
                estimated_coverage: 0.0, // TODO: Calculate
                duration_ms: duration.as_millis() as u64,
            })
        }

        fn supported_languages(&self) -> Vec<String> {
            self.parsers.languages().iter().map(|s| s.to_string()).collect()
        }

        fn supported_frameworks(&self) -> Vec<FrameworkInfo> {
            // TODO: Implement
            vec![]
        }

        async fn analyze(&self, path: &str) -> Result<AnalysisResult, TestGenError> {
            // TODO: Implement
            unimplemented!()
        }
    }
}
```

**Cargo.toml:**
```toml
[package]
name = "swe-testgen-core"
version = "0.1.0"
edition = "2021"

[package.metadata]
internal = true

[dependencies]
swe-testgen-common = { path = "../swe-testgen-common" }
swe-testgen-spi = { path = "../swe-testgen-spi" }
swe-testgen-api = { path = "../swe-testgen-api" }
async-trait = "0.1"
tokio = { version = "1.0", features = ["sync"] }

# Parser implementations
tree-sitter = { version = "0.20", optional = true }
tree-sitter-typescript = { version = "0.20", optional = true }
tree-sitter-python = { version = "0.20", optional = true }
tree-sitter-rust = { version = "0.20", optional = true }

[features]
default = ["typescript", "python"]
typescript = ["tree-sitter", "tree-sitter-typescript"]
python = ["tree-sitter", "tree-sitter-python"]
rust = ["tree-sitter", "tree-sitter-rust"]
all-languages = ["typescript", "python", "rust"]
```

### Layer 5: Facade (Consumer Entry Point)

**Responsibility:** Simplified API that consumers actually use. The **only** crate visible to external consumers.

**Rust Implementation:**
```rust
// swe-testgen/src/lib.rs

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
```

**Cargo.toml:**
```toml
[package]
name = "swe-testgen"
version = "0.1.0"
edition = "2021"
description = "SWE TestGen - From code to coverage, automatically"
license = "Apache-2.0"
repository = "https://github.com/example/swe-studio"
keywords = ["testing", "code-generation", "ai", "swe-studio"]
categories = ["development-tools::testing"]

# This is the ONLY crate consumers should depend on
[package.metadata]
public = true

[dependencies]
swe-testgen-common = { path = "../swe-testgen-common" }
swe-testgen-spi = { path = "../swe-testgen-spi" }
swe-testgen-api = { path = "../swe-testgen-api" }
swe-testgen-core = { path = "../swe-testgen-core" }
tokio = { version = "1.0", features = ["rt-multi-thread"] }

# Feature flags passthrough
[features]
default = ["typescript", "python"]
typescript = ["swe-testgen-core/typescript"]
python = ["swe-testgen-core/python"]
rust = ["swe-testgen-core/rust"]
all-languages = ["swe-testgen-core/all-languages"]
```

## Workspace Configuration

```toml
# crates/swe-testgen/Cargo.toml (workspace root)
[workspace]
resolver = "2"
members = [
    "swe-testgen-common",
    "swe-testgen-spi",
    "swe-testgen-api",
    "swe-testgen-core",
    "swe-testgen",  # Facade - the only "public" crate
]

[workspace.package]
version = "0.1.0"
edition = "2021"
license = "Apache-2.0"
repository = "https://github.com/example/swe-studio"

[workspace.dependencies]
serde = { version = "1.0", features = ["derive"] }
thiserror = "2.0"
async-trait = "0.1"
tokio = { version = "1.0", features = ["rt-multi-thread", "sync"] }
```

## Enforcing Consumer Isolation

Since Rust doesn't have JPMS-style qualified exports, use these strategies:

### 1. Publish Control

Only publish the facade crate to crates.io:

```bash
# Only publish the facade
cd crates/swe-testgen/swe-testgen
cargo publish

# Internal crates stay as path dependencies
# Never publish: swe-testgen-common, swe-testgen-spi, swe-testgen-api, swe-testgen-core
```

### 2. Documentation Hiding

```rust
// In internal crates
#![doc(hidden)]

//! Internal crate - do not depend on directly.
//! Use the `swe-testgen` facade crate instead.
```

### 3. Crate Naming Convention

```
swe-testgen          <- Public (consumers depend on this)
swe-testgen-common   <- Internal (suffix indicates internal)
swe-testgen-spi      <- Internal
swe-testgen-api      <- Internal
swe-testgen-core     <- Internal
```

### 4. Cargo.toml Metadata

```toml
[package.metadata]
internal = true  # Mark as internal (for tooling/documentation)
```

### 5. Visibility Modifiers

```rust
// In core crate - use pub(crate) extensively
pub(crate) struct InternalHelper { }

// Only expose what facade absolutely needs
pub use service::TestGenerationServiceImpl;  // Facade will use this
```

## Comparison Summary

| SEA Principle | Java JPMS | Rust Equivalent | Enforcement Level |
|---------------|-----------|-----------------|-------------------|
| P1. Enforced hiding | Qualified exports | `pub(crate)` + workspace | Convention + publish control |
| P2. Layered responsibility | 5 modules | 5 crates | Same |
| P3. Extension without modification | ServiceLoader | Trait objects + features | Same |
| P4. Flexible scaling | Aggregator nesting | Workspace nesting | Same |
| P5. Consumer simplicity | Single facade module | Single facade crate | Same |

## Fidelity Assessment

**Rust achieves ~90% SEA fidelity:**

| Aspect | Fidelity | Notes |
|--------|----------|-------|
| Layer structure | 100% | 5 crates map perfectly |
| Dependency flow | 100% | Same DAG structure |
| Consumer simplicity | 100% | Single crate dependency |
| Compile-time enforcement | 70% | `pub(crate)` is crate-local only |
| Runtime enforcement | 50% | No runtime module system |
| Extension mechanism | 90% | Traits + features vs ServiceLoader |

**Gap:** Rust cannot mechanically prevent consumers from adding internal crates to their `Cargo.toml`. Mitigation is through publish control and documentation.

## References

- [SEA Pattern Research Paper](../../../../../../swe-framework/adentic-se/llm/llm-provider/doc/papers/sea-pattern-research-paper.md)
- [Rust Module System](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- [Cargo Workspaces](https://doc.rust-lang.org/book/ch14-03-cargo-workspaces.html)
- [Visibility and Privacy in Rust](https://doc.rust-lang.org/reference/visibility-and-privacy.html)

---

## Document History

| Date | Version | Author | Changes |
|------|---------|--------|---------|
| 2025-12-16 | 1.0 | Development Team | Initial SEA to Rust mapping |
