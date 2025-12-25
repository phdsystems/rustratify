# Test Generation Data Flow Architecture

**TLDR:** This document describes the complete data flow architecture for the swe-testgen module, showing how test generation requests flow through the SEA-layered architecture, from source code parsing through analysis, generation, and template rendering to produce framework-specific test code.

## Table of Contents

- [Overview](#overview)
- [Layer Architecture](#layer-architecture)
- [Data Flow Diagram](#data-flow-diagram)
- [Frontend Layer](#frontend-layer)
- [Backend Layer](#backend-layer)
- [Core Layer (SEA Pattern)](#core-layer-sea-pattern)
- [Parser Pipeline](#parser-pipeline)
- [Generation Pipeline](#generation-pipeline)
- [Template Rendering Flow](#template-rendering-flow)
- [Coverage Analysis Flow](#coverage-analysis-flow)
- [Data Transformations](#data-transformations)
- [File References](#file-references)

## Overview

The test generator follows a layered SEA architecture with registry-based extensibility:

1. **Frontend** - React UI for test generation configuration
2. **Backend** - Tauri command handlers (if integrated)
3. **Core** - Multi-stage pipeline: Parse → Analyze → Generate → Render

## Layer Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                         FRONTEND                                     │
│                    gui/frontend/src/components/qa/                   │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐                  │
│  │TestGenPage  │  │  Config UI  │  │  Results    │                  │
│  │             │  │  Framework  │  │  Display    │                  │
│  └─────────────┘  └─────────────┘  └─────────────┘                  │
└─────────────────────────────────────────────────────────────────────┘
                           │ (Future: Tauri IPC)
                           │ Currently: Direct Rust API usage
┌──────────────────────────┼──────────────────────────────────────────┐
│                         BACKEND                                      │
│                    gui/backend/src/commands/                         │
│  ┌──────────────────────────────────────────────────────┐            │
│  │  (Future) Tauri Command Handlers                     │            │
│  │  - generate_tests(request) -> GenerateTestsResponse │            │
│  │  - analyze_file(path) -> AnalysisResult             │            │
│  │  - supported_languages() -> Vec<String>             │            │
│  └──────────────────────────────────────────────────────┘            │
└───────────────────────────────────────────────────────────────────────┘
                           │
┌───────────────────────────┼──────────────────────────────────────────┐
│                         CORE (SEA Pattern)                           │
│                    crates/swe-testgen/                               │
│                                                                       │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │ L3: API (swe-testgen-api/)                                  │    │
│  │   Trait: TestGenerationService                              │    │
│  │   Registries: ParserRegistry, GeneratorRegistry,            │    │
│  │               TemplateRegistry                              │    │
│  │   Types: GenerateTestsRequest, GenerateTestsResponse        │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                           │                                          │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │ L4: Core (swe-testgen-core/)                                │    │
│  │   TestGenerationServiceImpl                                 │    │
│  │   ├── DefaultParserRegistry                                 │    │
│  │   ├── DefaultGeneratorRegistry                              │    │
│  │   └── DefaultTemplateRegistry                               │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                           │                                          │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │ L2: SPI (swe-testgen-spi/)                                  │    │
│  │   Traits:                                                   │    │
│  │   - LanguageParser (parse, extract_functions/classes)       │    │
│  │   - TestGenerator (generate test cases)                     │    │
│  │   - FrameworkTemplate (render tests)                        │    │
│  │   Types: SyntaxTree, FunctionInfo, ClassInfo, TestCase      │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                           │                                          │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │ L4: Implementations (swe-testgen-core/)                     │    │
│  │                                                             │    │
│  │ Parsers:                                                    │    │
│  │   - TypeScriptParser   - RustParser                        │    │
│  │   - PythonParser       - JavaParser                        │    │
│  │   - GoParser                                               │    │
│  │                                                             │    │
│  │ Templates:                                                  │    │
│  │   - JestTemplate       - VitestTemplate                    │    │
│  │   - PlaywrightTemplate - PytestTemplate                    │    │
│  │   - RustTestTemplate   - JUnitTemplate                     │    │
│  │   - MockitoTemplate    - GoTestTemplate                    │    │
│  │                                                             │    │
│  │ Analyzers:                                                  │    │
│  │   - CodeAnalyzer       - CoverageAnalyzer                  │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                           │                                          │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │ L1: Common (swe-testgen-common/)                            │    │
│  │   Types: GenerateTestsRequest, GeneratedTest, TestType     │    │
│  │   Errors: TestGenError                                      │    │
│  └─────────────────────────────────────────────────────────────┘    │
└───────────────────────────────────────────────────────────────────────┘
```

## Data Flow Diagram

### Complete Generation Pipeline

```
┌────────────────────────────────────────────────────────────────────┐
│ INPUT: GenerateTestsRequest                                        │
│   - path: "src/calculator.rs"                                      │
│   - test_type: Unit                                                │
│   - coverage_target: 90                                            │
│   - functions: None (or specific function names)                   │
│   - include_edge_cases: true                                       │
└────────────┬───────────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────────┐
│ STEP 1: Language Detection                                         │
│   TestGenerationServiceImpl::detect_language()                     │
│   - Extract file extension: "rs"                                   │
│   - Match to language: "rust"                                      │
└────────────┬───────────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────────┐
│ STEP 2: Source Code Reading                                        │
│   std::fs::read_to_string(&path)                                   │
│   - Read file contents into String                                 │
└────────────┬───────────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────────┐
│ STEP 3: Parsing                                                    │
│   ParserRegistry::get_parser_for_extension("rs")                   │
│   → RustParser                                                     │
│                                                                     │
│   parser.parse(source) → SyntaxTree {                              │
│     root: Node { kind, start, end, children },                     │
│     source: String                                                 │
│   }                                                                 │
└────────────┬───────────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────────┐
│ STEP 4: Extraction                                                 │
│   parser.extract_functions(tree) → Vec<FunctionInfo>               │
│   parser.extract_classes(tree) → Vec<ClassInfo>                    │
│                                                                     │
│   FunctionInfo {                                                   │
│     name: "add",                                                   │
│     params: [ParamInfo { name: "a", type: "i32" },                 │
│               ParamInfo { name: "b", type: "i32" }],               │
│     return_type: Some("i32"),                                      │
│     is_async: false,                                               │
│     is_exported: true,                                             │
│     start_line: 10,                                                │
│     end_line: 12                                                   │
│   }                                                                 │
└────────────┬───────────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────────┐
│ STEP 5: Filtering (Optional)                                       │
│   If specific functions requested:                                 │
│     Filter functions by name                                       │
│   Else:                                                             │
│     Use all extracted functions/classes                            │
└────────────┬───────────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────────┐
│ STEP 6: Context Building                                           │
│   GenerationContext {                                              │
│     file_path: "src/calculator.rs",                                │
│     source_code: String,                                           │
│     functions: Vec<FunctionInfo>,                                  │
│     classes: Vec<ClassInfo>,                                       │
│     test_type: TestType::Unit,                                     │
│     coverage_target: 90,                                           │
│     include_edge_cases: true                                       │
│   }                                                                 │
└────────────┬───────────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────────┐
│ STEP 7: Test Generation                                            │
│   GeneratorRegistry::default_generator()                           │
│   generator.generate(&context) → Vec<GeneratedTest>                │
│                                                                     │
│   GeneratedTest {                                                  │
│     name: "test_add_positive_numbers",                             │
│     test_type: TestType::Unit,                                     │
│     target: "add",                                                 │
│     code: "#[test]\nfn test_add_positive_numbers() { ... }",       │
│     is_edge_case: false                                            │
│   }                                                                 │
└────────────┬───────────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────────┐
│ STEP 8: Coverage Estimation                                        │
│   estimate_coverage(tests, total_functions, total_classes)         │
│   - Count unique targets covered                                   │
│   - Calculate coverage ratio: covered / total                      │
│   - Add edge case bonus (up to 10%)                                │
│   → Estimated coverage: 95.0%                                      │
└────────────┬───────────────────────────────────────────────────────┘
             │
             ▼
┌────────────────────────────────────────────────────────────────────┐
│ OUTPUT: GenerateTestsResponse                                      │
│   success: true                                                    │
│   summary: "Generated 5 tests (2 edge cases) for src/calculator.rs"│
│   tests: Vec<GeneratedTest>                                        │
│   estimated_coverage: 95.0                                         │
│   duration_ms: 127                                                 │
└────────────────────────────────────────────────────────────────────┘
```

## Frontend Layer

**Location:** `/home/adentic/swe-studio/gui/frontend/src/components/qa/`

### Components

- **TestGenerationPage.tsx** - Main UI for test generation
  - File selection
  - Framework selection (Jest, Pytest, Rust Test, etc.)
  - Configuration options (coverage target, edge cases)
  - Generated test display

### Data Structures (TypeScript)

```typescript
interface GenerateTestsRequest {
  path: string;
  test_type: "Unit" | "Integration" | "E2E" | "Performance";
  coverage_target?: number;
  functions?: string[];
  include_edge_cases: boolean;
}

interface GeneratedTest {
  name: string;
  test_type: string;
  target: string;
  code: string;
  is_edge_case: boolean;
}

interface GenerateTestsResponse {
  success: boolean;
  summary: string;
  tests: GeneratedTest[];
  estimated_coverage: number;
  duration_ms: number;
}
```

## Backend Layer

**Location:** (Future integration in `/home/adentic/swe-studio/gui/backend/src/commands/`)

### Future Tauri Commands

```rust
#[tauri::command]
pub async fn generate_tests(
    request: GenerateTestsRequest
) -> Result<GenerateTestsResponse, String> {
    let service = TestGenerationServiceImpl::new();
    service.generate_tests(request)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn analyze_file(path: String) -> Result<AnalysisResult, String> {
    let service = TestGenerationServiceImpl::new();
    service.analyze(&path)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn supported_languages() -> Vec<String> {
    let service = TestGenerationServiceImpl::new();
    service.supported_languages()
}

#[tauri::command]
pub fn supported_frameworks() -> Vec<FrameworkInfo> {
    let service = TestGenerationServiceImpl::new();
    service.supported_frameworks()
}
```

## Core Layer (SEA Pattern)

### L3: API Layer

**Location:** `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-api/src/lib.rs`

Defines service interface and registries:

```rust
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

pub trait ParserRegistry: Send + Sync {
    fn get_parser(&self, language: &str) -> Option<&dyn LanguageParser>;
    fn get_parser_for_extension(&self, ext: &str) -> Option<&dyn LanguageParser>;
    fn languages(&self) -> Vec<&str>;
}

pub trait GeneratorRegistry: Send + Sync {
    fn get_generator(&self, name: &str) -> Option<&dyn TestGenerator>;
    fn default_generator(&self) -> &dyn TestGenerator;
}

pub trait TemplateRegistry: Send + Sync {
    fn get_template(&self, framework: &str, language: &str)
        -> Option<&dyn FrameworkTemplate>;
    fn frameworks_for_language(&self, language: &str) -> Vec<&str>;
}
```

### L4: Core Implementation

**Location:** `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-core/src/service/test_generation_service.rs`

```rust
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
}
```

**Pipeline Methods:**

1. `detect_language(path)` - Extract file extension
2. `parse_source(source, ext)` - Get parser and parse
3. `extract_testable_units(parser, tree)` - Extract functions/classes
4. `filter_testable_units(...)` - Apply request filters
5. `build_context(...)` - Create GenerationContext
6. `generate_tests_internal(context)` - Generate tests
7. `estimate_coverage(...)` - Calculate coverage estimate
8. `build_response(...)` - Package final response

### L2: SPI Layer

**Location:** `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-spi/src/lib.rs`

Provider interfaces:

```rust
#[async_trait]
pub trait LanguageParser: Send + Sync {
    fn language(&self) -> &str;
    fn extensions(&self) -> &[&str];
    fn parse(&self, source: &str) -> Result<SyntaxTree, TestGenError>;
    fn extract_functions(&self, tree: &SyntaxTree) -> Vec<FunctionInfo>;
    fn extract_classes(&self, tree: &SyntaxTree) -> Vec<ClassInfo>;
}

#[async_trait]
pub trait TestGenerator: Send + Sync {
    fn name(&self) -> &str;
    async fn generate(
        &self,
        context: &GenerationContext,
    ) -> Result<Vec<GeneratedTest>, TestGenError>;
}

pub trait FrameworkTemplate: Send + Sync {
    fn framework(&self) -> &str;
    fn language(&self) -> &str;
    fn render_test(&self, test_case: &TestCase) -> String;
    fn render_suite(&self, name: &str, tests: &[TestCase]) -> String;
}
```

### L1: Common Types

**Location:** `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-common/src/lib.rs`

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateTestsRequest {
    pub path: String,
    pub test_type: TestType,
    pub coverage_target: Option<u8>,
    pub functions: Option<Vec<String>>,
    pub include_edge_cases: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum TestType {
    Unit,
    Integration,
    E2E,
    Performance,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedTest {
    pub name: String,
    pub test_type: TestType,
    pub target: String,
    pub code: String,
    pub is_edge_case: bool,
}
```

## Parser Pipeline

```
┌──────────────────────────────────────────────────────────────┐
│ Source Code (String)                                         │
│ "pub fn add(a: i32, b: i32) -> i32 { a + b }"               │
└────────────┬─────────────────────────────────────────────────┘
             │
             ▼
┌──────────────────────────────────────────────────────────────┐
│ Language-Specific Parser                                     │
│ RustParser / TypeScriptParser / PythonParser / etc.         │
│                                                              │
│ parser.parse(source) → SyntaxTree                           │
└────────────┬─────────────────────────────────────────────────┘
             │
             ▼
┌──────────────────────────────────────────────────────────────┐
│ SyntaxTree                                                   │
│   root: Node {                                               │
│     kind: "function_declaration",                            │
│     start: 0,                                                │
│     end: 45,                                                 │
│     children: [                                              │
│       Node { kind: "identifier", ... },                      │
│       Node { kind: "parameters", ... },                      │
│       Node { kind: "return_type", ... },                     │
│       Node { kind: "block", ... }                            │
│     ]                                                        │
│   }                                                          │
└────────────┬─────────────────────────────────────────────────┘
             │
             ▼
┌──────────────────────────────────────────────────────────────┐
│ Extraction Phase                                             │
│                                                              │
│ parser.extract_functions(tree) → Vec<FunctionInfo>          │
│ parser.extract_classes(tree) → Vec<ClassInfo>               │
└────────────┬─────────────────────────────────────────────────┘
             │
             ▼
┌──────────────────────────────────────────────────────────────┐
│ Structured Information                                       │
│                                                              │
│ FunctionInfo {                                               │
│   name: "add",                                               │
│   params: [                                                  │
│     ParamInfo { name: "a", type_annotation: "i32" },        │
│     ParamInfo { name: "b", type_annotation: "i32" }         │
│   ],                                                         │
│   return_type: Some("i32"),                                 │
│   is_async: false,                                          │
│   is_exported: true,                                        │
│   start_line: 1,                                            │
│   end_line: 1                                               │
│ }                                                            │
└──────────────────────────────────────────────────────────────┘
```

### Parser Implementations

**Location:** `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-core/src/parser/`

- `typescript.rs` - TypeScriptParser
- `python.rs` - PythonParser
- `rust_lang.rs` - RustParser
- `java.rs` - JavaParser
- `go.rs` - GoParser

Each implements the `LanguageParser` trait.

## Generation Pipeline

```
┌──────────────────────────────────────────────────────────────┐
│ GenerationContext                                            │
│   - file_path: String                                        │
│   - source_code: String                                      │
│   - functions: Vec<FunctionInfo>                             │
│   - classes: Vec<ClassInfo>                                  │
│   - test_type: TestType                                      │
│   - coverage_target: u8                                      │
│   - include_edge_cases: bool                                 │
└────────────┬─────────────────────────────────────────────────┘
             │
             ▼
┌──────────────────────────────────────────────────────────────┐
│ TestGenerator                                                │
│ generator.generate(&context)                                 │
│                                                              │
│ For each function/method:                                    │
│   1. Analyze parameters and return type                      │
│   2. Infer test scenarios (happy path, edge cases, errors)   │
│   3. Generate test cases                                     │
└────────────┬─────────────────────────────────────────────────┘
             │
             ▼
┌──────────────────────────────────────────────────────────────┐
│ Vec<GeneratedTest>                                           │
│                                                              │
│ [                                                            │
│   GeneratedTest {                                            │
│     name: "test_add_positive_numbers",                       │
│     test_type: Unit,                                         │
│     target: "add",                                           │
│     code: "#[test]\nfn test_add_positive_numbers() {...}",   │
│     is_edge_case: false                                      │
│   },                                                         │
│   GeneratedTest {                                            │
│     name: "test_add_overflow",                               │
│     test_type: Unit,                                         │
│     target: "add",                                           │
│     code: "#[test]\nfn test_add_overflow() {...}",           │
│     is_edge_case: true                                       │
│   }                                                          │
│ ]                                                            │
└──────────────────────────────────────────────────────────────┘
```

## Template Rendering Flow

```
┌──────────────────────────────────────────────────────────────┐
│ TestCase (Internal Representation)                           │
│   name: "test_add_positive_numbers"                          │
│   target: "add"                                              │
│   setup: Some("let a = 2; let b = 3;")                       │
│   action: "let result = add(a, b);"                          │
│   assertions: ["assert_eq!(result, 5);"]                     │
│   teardown: None                                             │
└────────────┬─────────────────────────────────────────────────┘
             │
             ▼
┌──────────────────────────────────────────────────────────────┐
│ TemplateRegistry                                             │
│ get_template(framework: "rust-test", language: "rust")       │
│ → RustTestTemplate                                           │
└────────────┬─────────────────────────────────────────────────┘
             │
             ▼
┌──────────────────────────────────────────────────────────────┐
│ FrameworkTemplate::render_test(test_case)                   │
│                                                              │
│ RustTestTemplate renders to:                                │
│                                                              │
│ #[test]                                                      │
│ fn test_add_positive_numbers() {                             │
│     let a = 2;                                               │
│     let b = 3;                                               │
│     let result = add(a, b);                                  │
│     assert_eq!(result, 5);                                   │
│ }                                                            │
└────────────┬─────────────────────────────────────────────────┘
             │
             ▼
┌──────────────────────────────────────────────────────────────┐
│ Generated Test Code (String)                                 │
│ Ready to be written to test file                             │
└──────────────────────────────────────────────────────────────┘
```

### Template Implementations

**Location:** `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-core/src/template/`

- `jest.rs` - JestTemplate (TypeScript/JavaScript)
- `vitest.rs` - VitestTemplate (TypeScript/JavaScript)
- `playwright.rs` - PlaywrightTemplate (E2E)
- `pytest.rs` - PytestTemplate (Python)
- `rust_test.rs` - RustTestTemplate (Rust)
- `junit.rs` - JUnitTemplate (Java)
- `mockito.rs` - MockitoTemplate (Java with mocking)
- `go_test.rs` - GoTestTemplate (Go)

## Coverage Analysis Flow

```
┌──────────────────────────────────────────────────────────────┐
│ CoverageAnalyzer                                             │
│ (swe-testgen-core/src/analyzer/coverage_analyzer.rs)        │
└────────────┬─────────────────────────────────────────────────┘
             │
             ▼
┌──────────────────────────────────────────────────────────────┐
│ Input: Source files + Existing test files                    │
│                                                              │
│ 1. Parse source files to extract testable units              │
│ 2. Parse test files to identify what's tested                │
│ 3. Compare to find coverage gaps                             │
└────────────┬─────────────────────────────────────────────────┘
             │
             ▼
┌──────────────────────────────────────────────────────────────┐
│ CoverageReport                                               │
│   overall_coverage: f64                                      │
│   files: Vec<FileCoverage>                                   │
│   gaps: Vec<CoverageGap>                                     │
│   prioritized_gaps: Vec<PrioritizedGap>                      │
│                                                              │
│ FileCoverage {                                               │
│   file_path: "src/calculator.rs",                            │
│   functions: Vec<FunctionCoverage>,                          │
│   coverage_percentage: 75.0,                                 │
│   total_functions: 8,                                        │
│   tested_functions: 6                                        │
│ }                                                            │
│                                                              │
│ CoverageGap {                                                │
│   file_path: "src/calculator.rs",                            │
│   function_name: "divide",                                   │
│   gap_type: UncoveredFunction,                              │
│   priority: High                                             │
│ }                                                            │
└──────────────────────────────────────────────────────────────┘
```

**Location:** `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-core/src/analyzer/`

- `coverage_analyzer.rs` - Coverage gap detection
- `code_analyzer.rs` - Code structure analysis

## Data Transformations

### Request Flow

```
Frontend (Future)
┌─────────────────────────┐
│ {                       │
│   path: "src/lib.rs",   │
│   testType: "Unit",     │
│   coverageTarget: 90,   │
│   includeEdgeCases: true│
│ }                       │
└────────────┬────────────┘
             │ Tauri IPC / Direct API
             ▼
Common Type
┌─────────────────────────┐
│ GenerateTestsRequest {  │
│   path: String,         │
│   test_type: TestType,  │
│   coverage_target: u8,  │
│   include_edge_cases:   │
│     bool                │
│ }                       │
└─────────────────────────┘
```

### Parsing Flow

```
Source Code (String)
    ↓ parser.parse()
SyntaxTree { root: Node, source: String }
    ↓ parser.extract_functions()
Vec<FunctionInfo> {
  name, params, return_type, is_async, is_exported, lines
}
    ↓ build_context()
GenerationContext {
  file_path, source_code, functions, classes,
  test_type, coverage_target, include_edge_cases
}
```

### Generation Flow

```
GenerationContext
    ↓ generator.generate()
Vec<TestCase> {
  name, target, setup, action, assertions, teardown
}
    ↓ template.render_test()
Vec<GeneratedTest> {
  name, test_type, target, code, is_edge_case
}
    ↓ build_response()
GenerateTestsResponse {
  success, summary, tests, estimated_coverage, duration_ms
}
```

## File References

### Frontend (Future)
- `/home/adentic/swe-studio/gui/frontend/src/components/qa/TestGenerationPage.tsx` - Test generation UI
- `/home/adentic/swe-studio/gui/frontend/tests/e2e/qa/test-generation.spec.ts` - E2E tests

### Backend (Future)
- `/home/adentic/swe-studio/gui/backend/src/commands/` - Future Tauri command handlers

### Core Crates
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen/` - Facade crate
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-api/` - L3 API traits
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-core/` - L4 implementations
  - `src/service/test_generation_service.rs` - Main orchestration
  - `src/parser/` - Language parsers
    - `typescript.rs`, `python.rs`, `rust_lang.rs`, `java.rs`, `go.rs`
  - `src/generators/` - Test generators
  - `src/template/` - Framework templates
    - `jest.rs`, `vitest.rs`, `playwright.rs`, `pytest.rs`
    - `rust_test.rs`, `junit.rs`, `mockito.rs`, `go_test.rs`
  - `src/analyzer/` - Code and coverage analyzers
    - `code_analyzer.rs`, `coverage_analyzer.rs`
  - `src/registry/` - Registry implementations
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-spi/` - L2 provider traits
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-common/` - L1 common types

### Tests
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen-core/tests/` - Core tests
  - `parser_integration.rs` - Parser tests
  - `template_integration.rs` - Template tests
  - `analyzer_integration.rs` - Analyzer tests
  - `integration_tests.rs` - Full pipeline tests
  - `e2e_tests.rs` - End-to-end tests
  - `fixtures/` - Test fixtures

### Examples
- `/home/adentic/swe-studio/crates/swe-testgen/swe-testgen/examples/basic_usage.rs` - Usage examples
