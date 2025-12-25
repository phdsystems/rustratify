# Testing Workflow

This document describes the testing pipeline for swe-testgen.

## Test Layers

```
┌─────────────────────────────────────────────────────────────────┐
│                    Integration Tests                            │
│            (Real file parsing & generation)                     │
└─────────────────────────────────┬───────────────────────────────┘
                                  │
                                  ▼
┌─────────────────────────────────────────────────────────────────┐
│                    TestGenerationService                        │
│                     (swe-testgen-core)                          │
└─────────────────────────────────┬───────────────────────────────┘
                                  │
                                  ▼
┌─────────────────────────────────────────────────────────────────┐
│                       ASTParser                                 │
│                (tree-sitter + language grammars)                │
└─────────────────────────────────┬───────────────────────────────┘
                                  │
                                  ▼
┌─────────────────────────────────────────────────────────────────┐
│                    Language Grammars                            │
│        (TypeScript, Python, Rust, Java, Go)                     │
└─────────────────────────────────────────────────────────────────┘
```

## Test Types

### 1. Unit Tests (Rust)

Location: `swe-testgen-core/src/**/*.rs` (inline tests)

```bash
cargo test -p swe-testgen-core --lib
```

Tests individual functions in isolation.

### 2. Parser Tests

Test each language parser independently:

```bash
# Default languages (TypeScript + Python)
cargo test -p swe-testgen-core

# Specific language
cargo test -p swe-testgen-core --features rust

# All languages
cargo test -p swe-testgen-core --features all-languages
```

### 3. Integration Tests

Location: `swe-testgen-core/tests/`

```bash
cargo test -p swe-testgen-core --test '*'
```

Tests complete workflows with real sample files.

## Test Fixtures

Location: `swe-testgen-core/tests/fixtures/`

```
fixtures/
├── typescript/
│   ├── simple-function.ts
│   ├── class-with-methods.ts
│   └── async-functions.ts
├── python/
│   ├── simple-function.py
│   ├── class-with-methods.py
│   └── decorators.py
├── rust/
│   ├── simple-function.rs
│   ├── impl-block.rs
│   └── traits.rs
└── go/
    ├── simple-function.go
    ├── struct-methods.go
    └── interfaces.go
```

## Running Tests

### Run All Tests

```bash
cargo test -p swe-testgen-core -p swe-testgen-spi -p swe-testgen-api -p swe-testgen-common -p swe-testgen
```

### Run with Specific Feature

```bash
cargo test -p swe-testgen-core --features typescript
cargo test -p swe-testgen-core --features python
cargo test -p swe-testgen-core --features rust
cargo test -p swe-testgen-core --features java
cargo test -p swe-testgen-core --features go
```

### Run with All Languages

```bash
cargo test -p swe-testgen-core --features all-languages
```

## Test Coverage by Component

| Component | Test Type | Coverage |
|-----------|-----------|----------|
| AST Parser | Unit + Integration | Parse accuracy |
| Code Analyzer | Unit | Extraction correctness |
| Coverage Analyzer | Unit | Gap detection |
| Template Engine | Unit | Template rendering |
| Test Generator | Integration | End-to-end generation |

## Key Test Cases

### Parser Tests

```rust
#[test]
fn test_parse_typescript_function() {
    let parser = ASTParser::new();
    let source = "function add(a: number, b: number): number { return a + b; }";

    let result = parser.parse(source, "typescript");
    assert!(result.is_ok());

    let functions = parser.extract_functions(&result.unwrap());
    assert_eq!(functions.len(), 1);
    assert_eq!(functions[0].name, "add");
}
```

### Code Analyzer Tests

```rust
#[test]
fn test_find_testable_units() {
    let analyzer = CodeAnalyzer::new();
    let structure = analyzer.analyze(&ast);

    let units = analyzer.find_testable_units(&structure);
    assert!(!units.is_empty());
    assert!(units.iter().all(|u| u.is_public));
}
```

### Generation Tests

```rust
#[test]
fn test_generate_test_for_function() {
    let generator = TestGenerator::new();
    let context = GenerationContext {
        function: FunctionInfo { name: "add", ... },
        framework: TestFramework::Jest,
    };

    let tests = generator.generate(&context);
    assert!(!tests.is_empty());

    // Validate generated code is parseable
    for test in &tests {
        assert!(is_valid_syntax(&test.code, "typescript"));
    }
}
```

## CI Pipeline

```yaml
- name: Check (default)
  run: cargo check -p swe-testgen-core

- name: Check (all languages)
  run: cargo check -p swe-testgen-core --features all-languages

- name: Test (default)
  run: cargo test -p swe-testgen-core

- name: Test (all languages)
  run: cargo test -p swe-testgen-core --features all-languages

- name: Clippy
  run: cargo clippy -p swe-testgen-core --features all-languages -- -D warnings

- name: Doc
  run: cargo doc -p swe-testgen-core --no-deps
```

## Adding New Language Support

1. Add tree-sitter grammar dependency in `Cargo.toml`
2. Create feature flag for the language
3. Add parser initialization in `ASTParser`
4. Create language-specific queries
5. Add test fixtures in `tests/fixtures/<language>/`
6. Write parser tests
7. Update `all-languages` feature

## Debugging Tests

### Verbose Output

```bash
RUST_LOG=debug cargo test -p swe-testgen-core -- --nocapture
```

### Single Test

```bash
cargo test -p swe-testgen-core test_parse_typescript_function
```

### Parser Debugging

```bash
# Use tree-sitter CLI to inspect parse tree
tree-sitter parse tests/fixtures/typescript/simple-function.ts
```

## Test Execution Sequence

```mermaid
sequenceDiagram
    participant Dev as Developer
    participant Cargo as cargo test
    participant Test as Test Function
    participant Parser as ASTParser
    participant Grammar as tree-sitter Grammar
    participant Fixture as Test Fixture

    Dev->>Cargo: cargo test -p swe-testgen-core --features typescript
    Cargo->>Test: run test_parse_typescript_function()

    Test->>Parser: ASTParser::new()
    Parser->>Grammar: load tree-sitter-typescript
    Grammar-->>Parser: Language

    Test->>Test: load fixture("typescript/simple-function.ts")
    Test->>Fixture: read file
    Fixture-->>Test: source code

    Test->>Parser: parse(source, "typescript")
    Parser->>Grammar: parser.parse(source)

    Note over Grammar: Build syntax tree<br/>Node types: function_declaration<br/>identifier, parameters, etc.

    Grammar-->>Parser: Tree
    Parser-->>Test: Result<Tree>

    Test->>Parser: extract_functions(&tree)
    Parser->>Parser: query tree for functions
    Parser-->>Test: Vec<FunctionInfo>

    Test->>Test: assert_eq!(functions.len(), 1)
    Test->>Test: assert_eq!(functions[0].name, "add")

    Test-->>Cargo: test passed
    Cargo-->>Dev: ok
```

## Integration Test Pipeline

```mermaid
flowchart TB
    subgraph Developer["Developer Machine"]
        IDE[IDE / Terminal]
    end

    subgraph Tests["Test Layers"]
        Unit[Unit Tests<br/>swe-testgen-core/src/*.rs]
        Integration[Integration Tests<br/>swe-testgen-core/tests/]
    end

    subgraph Fixtures["Test Fixtures"]
        TS[typescript/<br/>simple-function.ts<br/>class-with-methods.ts<br/>async-functions.ts]
        PY[python/<br/>simple-function.py<br/>decorators.py]
        RS[rust/<br/>impl-block.rs<br/>traits.rs]
        GO[go/<br/>struct-methods.go<br/>interfaces.go]
    end

    subgraph Core["swe-testgen-core"]
        Parser[ASTParser]
        Analyzer[CodeAnalyzer]
        Generator[TestGenerator]
    end

    subgraph Grammars["tree-sitter Grammars"]
        TSG[tree-sitter-typescript]
        PYG[tree-sitter-python]
        RSG[tree-sitter-rust]
        GOG[tree-sitter-go]
    end

    IDE -->|cargo test| Tests

    Unit --> Parser
    Unit --> Analyzer
    Unit --> Generator

    Integration --> Fixtures
    Integration --> Parser

    Parser --> Grammars
    TSG --> TS
    PYG --> PY
    RSG --> RS
    GOG --> GO

    style Tests fill:#1e3a5f
    style Fixtures fill:#2d4a3e
    style Core fill:#2d2d2d
    style Grammars fill:#4a2d4a
```

## Parser Test Workflow

```mermaid
sequenceDiagram
    participant Test as Parser Test
    participant Parser as ASTParser
    participant TS as tree-sitter
    participant Query as Query Engine
    participant Fixture as Fixture File

    Test->>Fixture: load("class-with-methods.ts")
    Fixture-->>Test: source code

    Test->>Parser: parse(source, "typescript")
    Parser->>TS: set_language(typescript)
    Parser->>TS: parse(source, None)
    TS-->>Parser: Tree

    Parser-->>Test: Ok(Tree)

    Test->>Parser: extract_classes(&tree)
    Parser->>Query: run class query
    Query->>TS: query.captures(root_node)

    loop For each class
        TS-->>Query: class_declaration node
        Query->>Parser: ClassInfo
    end

    Parser-->>Test: Vec<ClassInfo>

    Test->>Test: assert class count
    Test->>Test: assert method names
    Test->>Test: assert visibility
```

## Test Generation Workflow

```mermaid
flowchart TD
    subgraph Input["Test Input"]
        Source[Source File<br/>function.ts]
        Config[Test Config<br/>framework: jest<br/>coverage: 80%]
    end

    subgraph Parse["1. Parse"]
        AST[ASTParser.parse]
        Extract[Extract Functions<br/>Classes, Methods]
    end

    subgraph Analyze["2. Analyze"]
        Units[Find Testable Units]
        Deps[Extract Dependencies]
        Behavior[Infer Behavior]
    end

    subgraph Generate["3. Generate"]
        Context[Build Context]
        AI[AI Generation]
        Template[Apply Template]
    end

    subgraph Validate["4. Validate"]
        Syntax[Syntax Check<br/>Re-parse generated code]
        Assert[Assertion Check]
    end

    subgraph Output["Test Output"]
        Tests[Generated Tests]
        Report[Generation Report]
    end

    Source --> AST
    Config --> Units
    AST --> Extract
    Extract --> Units
    Units --> Deps
    Units --> Behavior
    Deps --> Context
    Behavior --> Context
    Context --> AI
    AI --> Template
    Template --> Syntax
    Syntax -->|valid| Tests
    Syntax -->|invalid| AI
    Tests --> Report

    style Input fill:#2d4a3e
    style Parse fill:#1e3a5f
    style Analyze fill:#4a2d4a
    style Generate fill:#2d2d4a
    style Validate fill:#4a4a2d
    style Output fill:#2d4a3e
```

## Feature Flag Test Matrix

```mermaid
flowchart LR
    subgraph Features["Feature Flags"]
        Default[default<br/>typescript + python]
        All[all-languages<br/>All parsers]
        Single[Single Language<br/>--features rust]
    end

    subgraph Tests["Test Execution"]
        DefaultTests[Default Tests<br/>TS + Python fixtures]
        AllTests[All Tests<br/>All fixtures]
        SingleTests[Language Tests<br/>Specific fixtures]
    end

    subgraph CI["CI Pipeline"]
        Check1[cargo check]
        Check2[cargo check --features all-languages]
        Test1[cargo test]
        Test2[cargo test --features all-languages]
        Clippy[cargo clippy --features all-languages]
    end

    Default --> DefaultTests
    All --> AllTests
    Single --> SingleTests

    DefaultTests --> Check1
    DefaultTests --> Test1
    AllTests --> Check2
    AllTests --> Test2
    AllTests --> Clippy

    style Features fill:#1e3a5f
    style Tests fill:#2d4a3e
    style CI fill:#4a2d4a
```

## Test Maintenance

- Keep fixtures minimal and focused
- One fixture per language construct
- Update fixtures when grammar changes
- Test edge cases (empty files, errors)
