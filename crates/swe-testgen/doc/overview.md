# SWE TestGen Overview

> **TLDR:** AI-powered test generation using SEA pattern. Parses code with tree-sitter, analyzes coverage gaps, generates framework-specific tests (Jest, pytest, Rust #[test], Go test). Supports TypeScript, Python, Rust, Java, Go.

## Table of Contents
- [What](#what)
- [How](#how)
- [Why](#why)

## What

SWE TestGen is an AI-powered test generation engine that automatically generates unit, integration, and end-to-end tests.

**Features:**
- **Multi-Language Parsing** - Parse code structure with tree-sitter
- **Coverage Analysis** - Identify untested code and coverage gaps
- **AI Generation** - Generate tests using AI with framework-specific templates
- **Test Types** - Unit, integration, E2E, and edge case tests

**Supported Languages:**
| Language | Feature Flag | Test Framework |
|----------|--------------|----------------|
| TypeScript | `typescript` (default) | Jest, Vitest, Playwright |
| Python | `python` (default) | pytest |
| Rust | `rust` (optional) | #[test] |
| Java | `java` (optional) | JUnit 5 |
| Go | `go` (optional) | go test |

## How

### Architecture

SWE TestGen follows the 5-layer SEA (Stratified Encapsulation Architecture) pattern:

```
swe-testgen/
├── swe-testgen-common/   # L1: Types, config, errors
├── swe-testgen-spi/      # L2: LanguageParser, FrameworkTemplate traits
├── swe-testgen-api/      # L3: ParserRegistry, GeneratorRegistry traits
├── swe-testgen-core/     # L4: Parsers, generators, coverage analyzer
└── swe-testgen/          # L5: Facade (re-exports, factory functions)
```

### Layer Responsibilities

| Layer | Purpose |
|-------|---------|
| `swe-testgen-common` | Shared types: `TestCase`, `Coverage`, `GeneratedTest` |
| `swe-testgen-spi` | `LanguageParser`, `FrameworkTemplate` traits |
| `swe-testgen-api` | `ParserRegistry`, `GeneratorRegistry` traits |
| `swe-testgen-core` | Language parsers, template engine, coverage analyzer |
| `swe-testgen` | Factory functions, `TestGen` builder |

### Usage

```rust
use swe_testgen::*;

// Simple usage
let tests = TestGen::generate("src/lib.rs").await?;

// With configuration
let tests = TestGen::builder("src/lib.rs")
    .test_type(TestType::Unit)
    .coverage_target(80)
    .include_edge_cases(true)
    .generate()
    .await?;

for test in tests.tests {
    println!("Generated: {}", test.name);
    println!("{}", test.code);
}
```

### Test Generation Pipeline

```
1. Parse      → Extract functions, classes, methods via tree-sitter
2. Analyze    → Identify coverage gaps, prioritize targets
3. Generate   → AI generates test cases with context
4. Template   → Apply framework-specific templates
5. Validate   → Check generated test syntax
```

### Adding a New Language

1. Add tree-sitter grammar to dependencies
2. Implement `LanguageParser` trait in `swe-testgen-core`:
```rust
impl LanguageParser for RubyParser {
    fn language(&self) -> &str { "ruby" }
    fn extensions(&self) -> &[&str] { &[".rb"] }
    fn parse(&self, source: &str) -> Result<CodeStructure, ParseError> { ... }
}
```
3. Add framework templates for the language
4. Register in parser registry

## Why

### Why SEA Architecture?

1. **Extensibility** - Add new languages and frameworks without touching core code
2. **Testability** - Mock parsers and templates at SPI layer
3. **Separation** - Parsing, analysis, and generation are cleanly separated
4. **Reusability** - Use parsers without the full generation pipeline

### Why tree-sitter?

Compared to alternatives:

| Tool | Languages | Speed | Accuracy | Incremental |
|------|-----------|-------|----------|-------------|
| tree-sitter | 50+ | Fast | High | Yes |
| Regex | Any | Fast | Low | No |
| Language-specific | 1 | Varies | High | Varies |

tree-sitter provides:
- **Universal API** - Same interface for all languages
- **Incremental parsing** - Fast re-parsing on edits
- **Concrete syntax trees** - Full structural information
- **Error recovery** - Partial parses for invalid code

### Why AI + Templates?

Pure AI generation has issues:
- Inconsistent formatting
- Missing imports
- Framework misuse
- Hallucinated APIs

Pure template generation has issues:
- No understanding of code behavior
- Limited edge case coverage
- Boilerplate-heavy output

SWE TestGen combines both:
1. **AI** generates test logic based on code understanding
2. **Templates** ensure correct framework syntax and structure
3. **Validation** catches syntax errors before output

### Why Coverage-Driven?

Random test generation wastes effort on already-covered code. Coverage-driven generation:
1. Identifies untested functions
2. Prioritizes high-value targets (public APIs, complex logic)
3. Tracks estimated coverage improvement
4. Avoids duplicate coverage

## See Also

- [Architecture](3-design/architecture.md) - Detailed diagrams and data flow
- [Research Report](3-design/research-report.md) - Tool evaluation
- [ADR-0001](3-design/adr/0001-ast-parser-selection.md) - Parser selection decision
