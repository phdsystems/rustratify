# swe-testgen Tests

See [Testing Strategy](strategy.md) for general rules.

## Test Organization

| Category | Location | Dependencies | Run Command |
|----------|----------|--------------|-------------|
| Unit | `src/*.rs` | **Mocks** | `cargo test -p swe-testgen-core --lib` |
| Integration | `tests/*_integration.rs` | **Real components** | `cargo test -p swe-testgen-core --test parser_integration` |
| E2E | `tests/e2e/` | **Fixtures + real systems** | `cargo test -p swe-testgen-core --test e2e_tests` |

## Directory Structure

```
crates/swe-testgen/swe-testgen-core/tests/
├── e2e/                      # E2E tests (full workflows)
│   ├── mod.rs
│   └── parser_e2e.rs
├── e2e_tests.rs              # E2E entry point
├── analyzer_integration.rs   # Integration: coverage analysis
├── parser_integration.rs     # Integration: language parsing
├── template_integration.rs   # Integration: test generation
└── fixtures/                 # Test data
    ├── sample.ts
    ├── sample.py
    ├── sample.rs
    ├── sample.go
    └── sample.java
```

## Test Modules

### Integration Tests

#### `parser_integration.rs`
- Multi-language parser registration
- Function extraction per language
- Class/struct extraction

#### `analyzer_integration.rs`
- Coverage gap detection
- Analysis pipelines

#### `template_integration.rs`
- Test template generation
- Framework-specific output

### E2E Tests

#### `parser_e2e.rs`
Full parse → extract → validate workflows.

- `e2e_typescript_full_extraction_workflow`
- `e2e_python_full_extraction_workflow`
- `e2e_go_full_extraction_workflow`
- `e2e_rust_full_extraction_workflow`
- `e2e_java_full_extraction_workflow`
- `e2e_cross_language_extraction_consistency`
- `e2e_graceful_error_handling`
- `e2e_parse_performance_sanity`

## Running Tests

```bash
# All tests (default features)
cargo test -p swe-testgen-core

# With specific language features
cargo test -p swe-testgen-core --features "typescript,python,rust"

# All languages
cargo test -p swe-testgen-core --all-features

# E2E only
cargo test -p swe-testgen-core --test e2e_tests
```

## Fixtures

Sample source files for each supported language:

| File | Language | Features Tested |
|------|----------|-----------------|
| `sample.ts` | TypeScript | Functions, classes, async, generics |
| `sample.py` | Python | Functions, classes, decorators, async |
| `sample.rs` | Rust | Functions, impl blocks, traits |
| `sample.go` | Go | Functions, structs, methods, error returns |
| `sample.java` | Java | Classes, methods, annotations |

Each fixture includes an `add` function for cross-language consistency testing.
