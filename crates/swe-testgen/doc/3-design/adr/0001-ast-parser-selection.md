# ADR 0002: AST Parser Selection for SWE TestGen

## Status

Accepted

## Context

**SWE TestGen** ("From code to coverage, automatically") requires an AST (Abstract Syntax Tree) parser to analyze source code structure before generating tests. The parser must extract functions, classes, methods, parameters, and dependencies to provide context for intelligent test generation.

### Requirements

- **Multi-language support**: Must parse JavaScript, TypeScript, Python, Rust, Go, and potentially more languages
- **Performance**: Fast parsing for real-time analysis during development
- **Error tolerance**: Handle incomplete or syntactically invalid code gracefully
- **Rust integration**: Native integration with our Rust backend (Tauri)
- **Accuracy**: Correctly identify all testable code units
- **Maintainability**: Active development and community support

### Initial Consideration

We evaluated six major AST parsing options for the Test Generation Module.

## Decision

We will use **[tree-sitter](https://tree-sitter.github.io/)** as the primary AST parser for the Test Generation Module.

### Architecture

**Integration Point:** `crates/swe-testgen/swe-testgen-core/src/parsers/`

```rust
// Cargo.toml additions
[dependencies]
tree-sitter = "0.20"
tree-sitter-javascript = "0.20"
tree-sitter-typescript = "0.20"
tree-sitter-python = "0.20"
tree-sitter-rust = "0.20"
tree-sitter-go = "0.20"
```

**Usage Pattern:**
```rust
use tree_sitter::{Parser, Language, Query, QueryCursor};

pub struct MultiLanguageParser {
    parsers: HashMap<String, Parser>,
    queries: HashMap<String, Query>,
}

impl MultiLanguageParser {
    pub fn parse(&mut self, source: &str, language: &str) -> Result<Tree, ParseError> {
        let parser = self.parsers.get_mut(language)
            .ok_or(ParseError::UnsupportedLanguage)?;
        parser.parse(source, None)
            .ok_or(ParseError::ParseFailed)
    }

    pub fn extract_functions(&self, tree: &Tree, language: &str) -> Vec<FunctionInfo> {
        let query = self.queries.get(&format!("{}_functions", language)).unwrap();
        let mut cursor = QueryCursor::new();
        // ... extract function information using queries
    }
}
```

## Alternatives Considered

### Option 1: SWC (Speedy Web Compiler)

**How it works:**
- Rust-native JavaScript/TypeScript parser
- Used by Next.js, Parcel, and other modern tools
- Extremely fast (20x faster than Babel)

**Pros:**
- Fastest JS/TS parser available
- Full TypeScript type information
- Active development by Vercel
- Can also transform code

**Cons:**
- JavaScript/TypeScript only - cannot parse Python, Rust, Go
- SWC-specific AST format (not ESTree)
- Serialization overhead when returning AST to other components
- Would require multiple parsers for multi-language support

**Decision:** Rejected - Single-language limitation incompatible with IDE requirements

### Option 2: Oxc (Oxidation Compiler)

**How it works:**
- Rust-native JavaScript/TypeScript toolchain
- Claims to be the fastest parser available
- Growing ecosystem (linter, formatter, transformer)

**Pros:**
- Fastest parser benchmarks
- Full TypeScript support
- Modern Rust codebase

**Cons:**
- JavaScript/TypeScript only
- Newer project, less battle-tested
- Smaller community and ecosystem
- Would require multiple parsers for multi-language support

**Decision:** Rejected - Same single-language limitation as SWC

### Option 3: TypeScript Compiler API

**How it works:**
- Official TypeScript parser from Microsoft
- Full type checking and inference capabilities
- Used by TypeScript itself and VS Code

**Pros:**
- Complete type information
- Always up-to-date with TypeScript features
- Can resolve imports and analyze dependencies
- Official support

**Cons:**
- TypeScript/JavaScript only
- Significantly slower than Rust alternatives
- Heavy Node.js dependency
- Would require FFI bridge or subprocess for Rust integration
- Memory intensive

**Decision:** Rejected - Performance concerns and single-language limitation

### Option 4: Babel Parser (@babel/parser)

**How it works:**
- JavaScript parser that powers Babel compiler
- ESTree-compatible AST output
- Extensive plugin ecosystem

**Pros:**
- Mature and battle-tested
- ESTree standard AST format
- Rich plugin ecosystem
- Handles all JS/TS/JSX/Flow syntax

**Cons:**
- JavaScript only (JS/TS/JSX/Flow variants)
- Moderate performance (slower than Rust options)
- Would require FFI bridge for Rust integration
- Cannot parse Python, Rust, Go, etc.

**Decision:** Rejected - Performance and language limitations

### Option 5: Language-Specific Parsers (Multiple)

**How it works:**
- Use best-in-class parser for each language:
  - SWC for JavaScript/TypeScript
  - rustc parser for Rust
  - Python ast module for Python
  - go/parser for Go

**Pros:**
- Best performance per language
- Most accurate parsing for each language
- Native type information where available

**Cons:**
- High complexity - different APIs for each parser
- Inconsistent AST formats requiring normalization
- Maintenance burden of multiple dependencies
- Increased binary size
- No unified query interface

**Decision:** Rejected - Complexity outweighs benefits

### Option 6: tree-sitter (Selected)

**How it works:**
- Incremental parsing library written in C with Rust bindings
- Generates parsers from grammar specifications
- Used by GitHub (syntax highlighting), Neovim, Zed, Helix, and many modern editors
- Produces Concrete Syntax Trees (CST) that include all source tokens

**Pros:**
- 50+ language grammars available
- Consistent API across all languages
- Incremental parsing - fast re-parsing on edits
- Error-tolerant - produces valid tree even for incomplete code
- Native Rust bindings (tree-sitter crate)
- Powerful query language for pattern matching
- Battle-tested in production (GitHub, editors)
- Active development and community
- Low memory footprint
- Suitable for real-time IDE use

**Cons:**
- Produces CST not AST (more verbose, includes all tokens)
- Query language has learning curve
- Grammar quality varies by language (core languages are excellent)
- No built-in type information (would need separate type analysis)

**Decision:** Accepted - Best multi-language support with consistent API

## Comparison Table

| Feature | tree-sitter | SWC | Oxc | TS Compiler | Babel | Multi-Parser |
|---------|-------------|-----|-----|-------------|-------|--------------|
| **Languages** | 50+ | JS/TS | JS/TS | TS/JS | JS/TS | All (complex) |
| **Rust Native** | Bindings | Native | Native | No (FFI) | No (FFI) | Mixed |
| **Performance** | Fast | Fastest | Fastest | Slow | Moderate | Varies |
| **Error Tolerant** | Excellent | Good | Good | Poor | Poor | Varies |
| **Incremental** | Yes | No | No | No | No | No |
| **Type Info** | No | Yes | Yes | Full | No | Varies |
| **API Consistency** | Single API | Single | Single | Single | Single | Multiple |
| **Maintenance** | Low | Low | Low | Low | Low | High |
| **Battle-Tested** | GitHub, editors | Next.js | Newer | VS Code | Babel | N/A |

## Consequences

### Positive

- **Multi-language support**: Single codebase handles JS, TS, Python, Rust, Go, and 45+ other languages
- **Consistent API**: Same parsing and query interface regardless of language
- **Error tolerance**: Can analyze incomplete code during active development
- **Performance**: Fast enough for real-time analysis with incremental parsing
- **IDE alignment**: Same parser used by GitHub and modern editors ensures compatibility
- **Future-proof**: Adding new languages only requires adding grammar dependency
- **Rust integration**: Native bindings, no FFI complexity

### Negative

- **No type information**: For TypeScript type-aware analysis, may need supplementary TS Compiler API calls
- **Learning curve**: tree-sitter query language requires team learning
- **Grammar dependency**: Each language adds ~1-2MB to binary size
- **CST verbosity**: More nodes to traverse than pure AST

### Mitigation

1. **Type information gap**:
   - For most test generation, structural info (functions, classes, parameters) is sufficient
   - Can optionally invoke TypeScript Compiler API for deep type analysis when needed
   - Most generated tests don't require full type inference

2. **Query language learning**:
   - Create reusable query library for common patterns
   - Document patterns for each supported language
   - Use query playground for development

3. **Binary size**:
   - Only include grammars for languages we actively support
   - Consider lazy-loading grammars in future if size becomes concern

## Implementation Notes

### Directory Structure

```
crates/swe-testgen/
├── swe-testgen-core/
│   └── src/
│       └── parsers/
│           ├── mod.rs              # Parser module
│           ├── multi_lang.rs       # Multi-language parser wrapper
│           ├── queries/            # tree-sitter queries
│           │   ├── javascript.scm
│           │   ├── typescript.scm
│           │   ├── python.scm
│           │   ├── rust.scm
│           │   └── go.scm
│           └── extractors/         # Language-specific extractors
│               ├── mod.rs
│               ├── javascript.rs
│               ├── python.rs
│               └── rust.rs
```

### Sample Query (TypeScript Functions)

```scheme
; queries/typescript.scm
(function_declaration
  name: (identifier) @function.name
  parameters: (formal_parameters) @function.params
  return_type: (type_annotation)? @function.return_type
  body: (statement_block) @function.body
) @function

(method_definition
  name: (property_identifier) @method.name
  parameters: (formal_parameters) @method.params
  body: (statement_block) @method.body
) @method

(arrow_function
  parameters: (formal_parameters) @arrow.params
  body: (_) @arrow.body
) @arrow
```

### Performance Targets

| Operation | Target | Notes |
|-----------|--------|-------|
| Parse 1000-line file | < 50ms | Initial parse |
| Incremental re-parse | < 5ms | After small edit |
| Extract all functions | < 10ms | Using queries |
| Memory per file | < 5MB | Including tree |

## References

- [tree-sitter Official Documentation](https://tree-sitter.github.io/)
- [tree-sitter Rust Bindings](https://docs.rs/tree-sitter/)
- [tree-sitter Query Syntax](https://tree-sitter.github.io/tree-sitter/using-parsers#query-syntax)
- [GitHub's Use of tree-sitter](https://github.blog/2021-12-09-introducing-stack-graphs/)
- [SWC Documentation](https://swc.rs/)
- [Oxc Project](https://oxc-project.github.io/)
- [TypeScript Compiler API](https://github.com/microsoft/TypeScript/wiki/Using-the-Compiler-API)
- [Benchmark: TypeScript Parsers](https://dev.to/herrington_darkholme/benchmark-typescript-parsers-demystify-rust-tooling-performance-2go8)

## Date

2025-12-16

## Authors

- Development Team
