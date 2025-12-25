# FQL Testing Strategy

This document outlines the testing approach for the FQL project.

## Testing Philosophy

1. **Test at the appropriate level** - Unit tests for components, integration tests for interactions
2. **Fast feedback** - Tests should run quickly in development
3. **Comprehensive coverage** - Aim for high code coverage, especially in core logic
4. **Realistic scenarios** - Integration tests should reflect real-world usage
5. **Test failure cases** - Don't just test the happy path

## Testing Layers

### L1: Unit Tests

Test individual functions and modules in isolation.

**Location:** In the same crate as the code being tested

**Example:**
```rust
// fql-core/src/lexer.rs
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize_identifier() {
        let input = "path";
        let tokens = tokenize(input).unwrap();
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].kind, TokenKind::Identifier);
        assert_eq!(tokens[0].value, "path");
    }

    #[test]
    fn test_tokenize_field_expression() {
        let input = "path:*.rs";
        let tokens = tokenize(input).unwrap();
        assert_eq!(tokens.len(), 3);
        assert_eq!(tokens[0].kind, TokenKind::Identifier);
        assert_eq!(tokens[1].kind, TokenKind::Colon);
        assert_eq!(tokens[2].kind, TokenKind::String);
    }

    #[test]
    fn test_tokenize_invalid_syntax() {
        let input = "path:";
        let result = tokenize(input);
        assert!(result.is_err());
    }
}
```

### L2: Integration Tests

Test interactions between components.

**Location:** `tests/` directory in each crate

**Example:**
```rust
// fql-core/tests/query_execution.rs
use fql_core::{Parser, Executor};
use fql_spi::ContentSearchProvider;

#[test]
fn test_path_filter_and_content_search() {
    let query = "path:src/*.rs AND content:pub";
    let parser = Parser::new();
    let ast = parser.parse(query).unwrap();

    let executor = Executor::builder()
        .content_provider(MockContentProvider::new())
        .build();

    let results = executor.execute(&ast).unwrap();
    assert!(!results.is_empty());
}

#[test]
fn test_query_optimization() {
    // Test that path filters are applied before content search
    let query = "content:expensive AND path:single_file.rs";
    let parser = Parser::new();
    let ast = parser.parse(query).unwrap();

    let executor = Executor::builder()
        .content_provider(SpyContentProvider::new())
        .build();

    executor.execute(&ast).unwrap();

    // Verify content search was only called on one file
    assert_eq!(spy.search_calls(), 1);
}
```

### L3: End-to-End Tests

Test the entire system from query string to results.

**Location:** `tests/e2e/` directory

**Example:**
```rust
// fql/tests/e2e/search_queries.rs
use fql::QueryEngine;

#[test]
fn test_simple_content_search() {
    let engine = QueryEngine::default();
    let results = engine.search("content:TODO").unwrap();
    assert!(!results.is_empty());
}

#[test]
fn test_complex_boolean_query() {
    let engine = QueryEngine::default();
    let query = "(path:src/*.rs OR path:tests/*.rs) AND content:async NOT deprecated";
    let results = engine.search(query).unwrap();

    for result in results {
        assert!(result.path.ends_with(".rs"));
        assert!(result.path.contains("src/") || result.path.contains("tests/"));
        assert!(result.content.contains("async"));
        assert!(!result.content.contains("deprecated"));
    }
}
```

## Test Categories

### Functional Tests

Verify that features work as specified.

```rust
#[test]
fn test_glob_pattern_matching() {
    let query = "path:**/*.ts";
    let results = execute_query(query).unwrap();
    for result in results {
        assert!(result.path.ends_with(".ts"));
    }
}
```

### Edge Case Tests

Test boundary conditions and unusual inputs.

```rust
#[test]
fn test_empty_query() {
    let result = parse_query("");
    assert!(result.is_err());
}

#[test]
fn test_query_with_only_whitespace() {
    let result = parse_query("   ");
    assert!(result.is_err());
}

#[test]
fn test_very_long_query() {
    let query = "path:".to_string() + &"a".repeat(10000);
    let result = parse_query(&query);
    // Should handle gracefully
}
```

### Error Handling Tests

Verify proper error handling and messages.

```rust
#[test]
fn test_invalid_regex_pattern() {
    let query = "content:/[unclosed/";
    let result = parse_query(query);
    assert!(result.is_err());
    match result {
        Err(FqlError::ParseError(msg)) => {
            assert!(msg.contains("invalid regex"));
        }
        _ => panic!("Expected ParseError"),
    }
}
```

### Performance Tests

Measure and validate performance characteristics.

```rust
#[test]
fn test_query_execution_time() {
    let query = "path:**/*.rs";
    let start = Instant::now();
    let results = execute_query(query).unwrap();
    let duration = start.elapsed();

    assert!(duration < Duration::from_secs(1));
    println!("Found {} results in {:?}", results.len(), duration);
}
```

## Mocking and Test Doubles

### Mock Providers

Create mock implementations of SPI traits for testing.

```rust
// fql-core/tests/mocks/content_provider.rs
pub struct MockContentProvider {
    results: HashMap<String, Vec<SearchResult>>,
}

impl MockContentProvider {
    pub fn new() -> Self {
        Self {
            results: HashMap::new(),
        }
    }

    pub fn with_results(mut self, query: &str, results: Vec<SearchResult>) -> Self {
        self.results.insert(query.to_string(), results);
        self
    }
}

impl ContentSearchProvider for MockContentProvider {
    fn search(&self, query: &str, _paths: &[PathBuf]) -> Result<Vec<SearchResult>> {
        Ok(self.results.get(query).cloned().unwrap_or_default())
    }
}
```

### Spy Objects

Track calls and arguments for verification.

```rust
pub struct SpyContentProvider {
    search_calls: Arc<Mutex<Vec<(String, Vec<PathBuf>)>>>,
}

impl SpyContentProvider {
    pub fn search_calls(&self) -> usize {
        self.search_calls.lock().unwrap().len()
    }

    pub fn last_search_paths(&self) -> Vec<PathBuf> {
        self.search_calls.lock().unwrap().last()
            .map(|(_, paths)| paths.clone())
            .unwrap_or_default()
    }
}
```

## Property-Based Testing

Use `proptest` for generating test cases.

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_parse_always_produces_valid_ast(query in "[a-z]+:[*\\.a-z]+") {
        let ast = parse_query(&query);
        match ast {
            Ok(node) => {
                // Verify AST properties
                assert!(node.validate());
            }
            Err(_) => {
                // Parse error is acceptable
            }
        }
    }

    #[test]
    fn test_optimizer_preserves_semantics(query in any_valid_query()) {
        let ast = parse_query(&query).unwrap();
        let optimized = optimize(&ast);

        // Both should produce same results
        let results1 = execute(&ast).unwrap();
        let results2 = execute(&optimized).unwrap();
        assert_eq!(results1, results2);
    }
}

fn any_valid_query() -> impl Strategy<Value = String> {
    prop::string::string_regex("[a-z]+:[a-z0-9*./]+( AND [a-z]+:[a-z0-9*./]+)*").unwrap()
}
```

## Benchmarking

Use Criterion for performance benchmarks.

```rust
// benches/query_parsing.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use fql_core::Parser;

fn benchmark_parse_simple_query(c: &mut Criterion) {
    c.bench_function("parse simple query", |b| {
        b.iter(|| {
            let parser = Parser::new();
            parser.parse(black_box("path:*.rs"))
        });
    });
}

fn benchmark_parse_complex_query(c: &mut Criterion) {
    c.bench_function("parse complex query", |b| {
        b.iter(|| {
            let parser = Parser::new();
            parser.parse(black_box(
                "path:src/**/*.rs AND content:pub AND size:>1kb NOT test"
            ))
        });
    });
}

criterion_group!(benches, benchmark_parse_simple_query, benchmark_parse_complex_query);
criterion_main!(benches);
```

## Coverage Goals

| Component | Target Coverage | Current |
|-----------|----------------|---------|
| fql-common | 90% | TBD |
| fql-spi | 80% (trait definitions) | TBD |
| fql-api | 80% (trait definitions) | TBD |
| fql-core | 90% | TBD |
| fql | 80% | TBD |

## Running Tests

```bash
# All tests
cargo test --workspace

# Specific crate
cargo test -p fql-core

# Specific test
cargo test test_parse_simple_query

# With output
cargo test -- --nocapture

# Coverage report
cargo tarpaulin --workspace --out Html

# Benchmarks
cargo bench --workspace
```

## Test Organization

```
fql-core/
├── src/
│   ├── lexer.rs
│   │   └── #[cfg(test)] mod tests { ... }  # Unit tests
│   ├── parser.rs
│   │   └── #[cfg(test)] mod tests { ... }
│   └── executor.rs
│       └── #[cfg(test)] mod tests { ... }
├── tests/
│   ├── integration/
│   │   ├── query_execution.rs
│   │   └── optimization.rs
│   ├── e2e/
│   │   └── search_queries.rs
│   └── mocks/
│       ├── content_provider.rs
│       └── path_provider.rs
└── benches/
    ├── query_parsing.rs
    └── query_execution.rs
```

## Continuous Integration

Tests run automatically on:
- Every push to a branch
- Every pull request
- Nightly builds

CI pipeline includes:
1. Unit tests
2. Integration tests
3. Linting (clippy)
4. Formatting check (rustfmt)
5. Coverage report
6. Benchmarks (on main branch)

## Best Practices

1. **Test naming** - Use descriptive names: `test_<what>_<scenario>_<expected_result>`
2. **AAA pattern** - Arrange, Act, Assert
3. **One assertion per test** - Makes failures easier to diagnose
4. **Use test fixtures** - Share setup code across tests
5. **Clean up** - Tests should not leave side effects
6. **Document tests** - Complex tests should have comments explaining intent
7. **Keep tests fast** - Slow tests discourage running them frequently
8. **Parallel-safe** - Tests should not interfere with each other

## Resources

- [Rust Book - Testing](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [Criterion.rs](https://github.com/bheisler/criterion.rs) - Benchmarking
- [proptest](https://github.com/proptest-rs/proptest) - Property testing
- [cargo-tarpaulin](https://github.com/xd009642/tarpaulin) - Code coverage
