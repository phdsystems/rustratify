# Sequence Diagrams

> **TLDR:** Documents the call sequences for the swe-testgen SEA module. Currently core-only (no GUI integration), showing the internal flow through Facade → Service → Registries → Parsers/Generators/Templates.

## Table of Contents

- [Overview](#overview)
- [Architecture Note](#architecture-note)
- [generate_tests Sequence](#generate_tests-sequence)
- [analyze Sequence](#analyze-sequence)
- [supported_languages Sequence](#supported_languages-sequence)
- [supported_frameworks Sequence](#supported_frameworks-sequence)

## Overview

This document describes the actual call sequences for the swe-testgen SEA module. The module follows the SEA (Service-Event-API) pattern with 5 layers:

- **L5 (Facade)**: `crates/swe-testgen/swe-testgen/src/lib.rs`
- **L4 (Core)**: `crates/swe-testgen/swe-testgen-core/src/`
- **L3 (API)**: `crates/swe-testgen/swe-testgen-api/src/lib.rs`
- **L2 (SPI)**: `crates/swe-testgen/swe-testgen-spi/src/lib.rs`
- **L1 (Common)**: `crates/swe-testgen/swe-testgen-common/src/lib.rs`

## Architecture Note

**swe-testgen is currently NOT integrated with the GUI backend.** The sequences below document the core-only flow. When GUI integration is added, it will follow this pattern:

```
Frontend (Future)           Backend (Future)                Core (Current)
─────────                   ────────                        ────
gui/frontend/src/           gui/backend/src/                crates/swe-testgen/
components/testgen/         commands/testgen/               swe-testgen/src/lib.rs
                            (not yet implemented)
```

For now, swe-testgen is used as a library directly or via CLI tools.

## generate_tests Sequence

```
Consumer Code               Facade                          Core Service
─────────────               ───────                         ────────────
app.rs or CLI               crates/swe-testgen/             crates/swe-testgen-core/
                            swe-testgen/src/lib.rs          src/service/test_generation_service.rs
     │                           │                              │
     │ TestGen::builder(path)    │                              │
     │   .test_type(Unit)        │                              │
     │   .coverage_target(90)    │                              │
     │   .include_edge_cases()   │                              │
     │   .generate()             │                              │
     ├──────────────────────────>│                              │
     │                           │                              │
     │                           │ Build GenerateTestsRequest   │
     │                           │ {                            │
     │                           │   path,                      │
     │                           │   test_type,                 │
     │                           │   coverage_target,           │
     │                           │   functions,                 │
     │                           │   include_edge_cases         │
     │                           │ }                            │
     │                           │                              │
     │                           │ TestGenerationServiceImpl    │
     │                           │ ::new()                      │
     │                           │                              │
     │                           │ service.generate_tests(      │
     │                           │   request)                   │
     │                           ├─────────────────────────────>│
     │                           │                              │
     │                           │                              │ detect_language(path)
     │                           │                              │ - Extract file extension
     │                           │                              │
     │                           │                              │ read_to_string(path)
     │                           │                              │
     │                           │                              │ parse_source(source, ext)
     │                           │                              │   parsers.get_parser_
     │                           │                              │   for_extension(ext)
     │                           │                              │     │
     │                           │                              │     └─> TypeScriptParser
     │                           │                              │         PythonParser
     │                           │                              │         RustParser
     │                           │                              │         JavaParser
     │                           │                              │         GoParser
     │                           │                              │
     │                           │                              │   parser.parse(source)
     │                           │                              │   -> SyntaxTree
     │                           │                              │
     │                           │                              │ extract_testable_units()
     │                           │                              │   parser.extract_functions()
     │                           │                              │   parser.extract_classes()
     │                           │                              │   -> (Vec<FunctionInfo>,
     │                           │                              │       Vec<ClassInfo>)
     │                           │                              │
     │                           │                              │ filter_testable_units()
     │                           │                              │   if request.functions:
     │                           │                              │     filter by name
     │                           │                              │
     │                           │                              │ build_context()
     │                           │                              │   GenerationContext {
     │                           │                              │     file_path,
     │                           │                              │     source_code,
     │                           │                              │     functions,
     │                           │                              │     classes,
     │                           │                              │     test_type,
     │                           │                              │     coverage_target,
     │                           │                              │     include_edge_cases
     │                           │                              │   }
     │                           │                              │
     │                           │                              │ generate_tests_internal()
     │                           │                              │   generators.default_
     │                           │                              │   generator()
     │                           │                              │     │
     │                           │                              │     └─> AITestGenerator
     │                           │                              │         or MockGenerator
     │                           │                              │
     │                           │                              │   generator.generate(ctx)
     │                           │                              │   -> Vec<GeneratedTest>
     │                           │                              │
     │                           │                              │ estimate_coverage()
     │                           │                              │   - Count covered targets
     │                           │                              │   - Factor in edge cases
     │                           │                              │   - Calculate percentage
     │                           │                              │
     │                           │                              │ build_response()
     │                           │                              │   GenerateTestsResponse {
     │                           │                              │     success,
     │                           │                              │     summary,
     │                           │                              │     tests,
     │                           │                              │     estimated_coverage,
     │                           │                              │     duration_ms
     │                           │                              │   }
     │                           │<─────────────────────────────┤
     │                           │ GenerateTestsResponse        │
     │<──────────────────────────┤                              │
     │ for test in response.tests {                             │
     │   println!("{}", test.code)                              │
     │ }                         │                              │
```

**Key Implementation Details:**

1. **Language Detection**: Uses file extension to select appropriate parser
2. **Parsing**: Tree-sitter based parsers for TypeScript, Python, Rust, Java, Go
3. **Structure Extraction**: Extracts functions, classes, methods with metadata
4. **Filtering**: Optional filtering by specific function names
5. **Context Building**: Packages all information for generation
6. **Test Generation**: AI-powered or mock-based generation strategies
7. **Coverage Estimation**: Heuristic based on covered units and edge cases
8. **Response Building**: Packages generated tests with metadata

**Registries Used:**
- `ParserRegistry`: Maps file extensions to language parsers
- `GeneratorRegistry`: Provides test generation strategies
- `TemplateRegistry`: Provides framework-specific templates (used by generators)

## analyze Sequence

```
Consumer Code               Facade                          Core Service
─────────────               ───────                         ────────────
app.rs or CLI               crates/swe-testgen/             crates/swe-testgen-core/
                            swe-testgen/src/lib.rs          src/service/test_generation_service.rs
     │                           │                              │
     │ TestGen::service()        │                              │
     │   .analyze(path)          │                              │
     ├──────────────────────────>│                              │
     │                           │                              │
     │                           │ TestGenerationServiceImpl    │
     │                           │ ::new()                      │
     │                           │                              │
     │                           │ service.analyze(path)        │
     │                           ├─────────────────────────────>│
     │                           │                              │
     │                           │                              │ detect_language(path)
     │                           │                              │
     │                           │                              │ read_to_string(path)
     │                           │                              │
     │                           │                              │ parse_source(source, ext)
     │                           │                              │   parser.parse()
     │                           │                              │   -> SyntaxTree
     │                           │                              │
     │                           │                              │ extract_testable_units()
     │                           │                              │   -> (functions, classes)
     │                           │                              │
     │                           │                              │ Count lines_of_code
     │                           │                              │   filter non-empty,
     │                           │                              │   non-comment lines
     │                           │                              │
     │                           │                              │ Calculate complexity_score
     │                           │                              │   - Function count
     │                           │                              │   - Avg parameters
     │                           │                              │   - Avg lines per fn
     │                           │                              │   Formula:
     │                           │                              │   (fn_count * 0.5) +
     │                           │                              │   (avg_params * 2.0) +
     │                           │                              │   (avg_lines * 0.1)
     │                           │                              │
     │                           │                              │ Build AnalysisResult {
     │                           │                              │   file_path,
     │                           │                              │   language,
     │                           │                              │   functions,
     │                           │                              │   classes,
     │                           │                              │   lines_of_code,
     │                           │                              │   complexity_score
     │                           │                              │ }
     │                           │<─────────────────────────────┤
     │                           │ AnalysisResult               │
     │<──────────────────────────┤                              │
     │ println!("Language: {}",  │                              │
     │   result.language);       │                              │
     │ println!("Functions: {}",│                              │
     │   result.functions.len()) │                              │
```

**Key Implementation Details:**
- Analysis without generation (no AI calls)
- Complexity score is a heuristic metric
- Useful for understanding code before test generation
- Returns structured metadata about the code

## supported_languages Sequence

```
Consumer Code               Facade                          Core Service
─────────────               ───────                         ────────────
app.rs or CLI               crates/swe-testgen/             crates/swe-testgen-core/
                            swe-testgen/src/lib.rs          src/service/test_generation_service.rs
     │                           │                              │
     │ TestGen::supported_       │                              │
     │ languages()               │                              │
     ├──────────────────────────>│                              │
     │                           │                              │
     │                           │ TestGenerationServiceImpl    │
     │                           │ ::new()                      │
     │                           │                              │
     │                           │ service.supported_           │
     │                           │ languages()                  │
     │                           ├─────────────────────────────>│
     │                           │                              │
     │                           │                              │ parsers.languages()
     │                           │                              │   -> Vec<&str>
     │                           │                              │
     │                           │                              │ Convert to Vec<String>
     │                           │<─────────────────────────────┤
     │                           │ Vec<String>                  │
     │<──────────────────────────┤                              │
     │ ["typescript", "python",  │                              │
     │  "rust", "java", "go"]    │                              │
```

**Key Implementation Details:**
- Queries the `ParserRegistry` for registered languages
- List depends on enabled Cargo features
- Default includes: TypeScript, Python, Rust
- Optional: Java, Go (via features)

## supported_frameworks Sequence

```
Consumer Code               Facade                          Core Service
─────────────               ───────                         ────────────
app.rs or CLI               crates/swe-testgen/             crates/swe-testgen-core/
                            swe-testgen/src/lib.rs          src/service/test_generation_service.rs
     │                           │                              │
     │ TestGen::service()        │                              │
     │   .supported_frameworks() │                              │
     ├──────────────────────────>│                              │
     │                           │                              │
     │                           │ service.supported_           │
     │                           │ frameworks()                 │
     │                           ├─────────────────────────────>│
     │                           │                              │
     │                           │                              │ Known frameworks list:
     │                           │                              │ - jest (typescript)
     │                           │                              │ - vitest (typescript)
     │                           │                              │ - playwright (typescript)
     │                           │                              │ - pytest (python)
     │                           │                              │ - rust-test (rust)
     │                           │                              │ - junit (java)
     │                           │                              │ - mockito (java)
     │                           │                              │ - go-test (go)
     │                           │                              │
     │                           │                              │ For each framework:
     │                           │                              │   templates.get_template
     │                           │                              │   (framework, language)
     │                           │                              │   if exists:
     │                           │                              │     add FrameworkInfo
     │                           │                              │
     │                           │                              │ Vec<FrameworkInfo> {
     │                           │                              │   name,
     │                           │                              │   language,
     │                           │                              │   description
     │                           │                              │ }
     │                           │<─────────────────────────────┤
     │                           │ Vec<FrameworkInfo>           │
     │<──────────────────────────┤                              │
     │ for framework in result { │                              │
     │   println!("{}: {}",      │                              │
     │     framework.name,       │                              │
     │     framework.description)│                              │
     │ }                         │                              │
```

**Key Implementation Details:**
- Queries the `TemplateRegistry` for registered framework templates
- Only returns frameworks that have actual template implementations
- Each framework has language, name, and description
- Used for discovery and documentation

## Future GUI Integration

When swe-testgen is integrated with the GUI, the sequence will extend as follows:

```
Frontend (Future)           Backend (Future)                Facade → Core (Current)
─────────                   ────────                        ─────────────
gui/frontend/src/           gui/backend/src/                crates/swe-testgen/
components/testgen/         commands/testgen/               swe-testgen/src/lib.rs
TestGenPanel.tsx            mod.rs
     │                           │                              │
     │ invoke("generate_         │                              │
     │ tests", {path,            │                              │
     │ config})                  │                              │
     ├──────────────────────────>│                              │
     │                           │                              │
     │                           │ Convert request              │
     │                           │ Create TestGenBuilder        │
     │                           │                              │
     │                           │ TestGen::builder(path)       │
     │                           │   .test_type(config.type)    │
     │                           │   .generate()                │
     │                           ├─────────────────────────────>│
     │                           │                              │
     │                           │                              │ (See generate_tests
     │                           │                              │  sequence above)
     │                           │<─────────────────────────────┤
     │                           │ GenerateTestsResponse        │
     │<──────────────────────────┤                              │
     │ Display generated tests   │                              │
```

**Planned Tauri Commands:**
- `generate_tests`: Generate tests for a file
- `analyze_file`: Analyze file without generation
- `list_supported_languages`: Query available parsers
- `list_supported_frameworks`: Query available templates
