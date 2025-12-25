# FQL Developer Guide

This guide helps developers understand and contribute to the FQL codebase.

## Project Structure

```
swe-fql/
├── fql-common/         # Shared types and utilities
│   ├── src/
│   │   ├── ast.rs      # AST node definitions
│   │   ├── token.rs    # Token types
│   │   ├── result.rs   # Search result types
│   │   └── error.rs    # Error types
│   └── Cargo.toml
│
├── fql-spi/           # Service Provider Interface
│   ├── src/
│   │   ├── content.rs  # ContentSearchProvider trait
│   │   ├── path.rs     # PathProvider trait
│   │   ├── metadata.rs # MetadataProvider trait
│   │   └── symbol.rs   # SymbolProvider trait
│   └── Cargo.toml
│
├── fql-api/           # Consumer API traits
│   ├── src/
│   │   ├── engine.rs   # QueryEngine trait
│   │   ├── parser.rs   # Parser trait
│   │   └── stream.rs   # ResultStream trait
│   └── Cargo.toml
│
├── fql-core/          # Implementation
│   ├── src/
│   │   ├── lexer.rs    # Tokenization
│   │   ├── parser.rs   # AST construction
│   │   ├── optimizer.rs # Query optimization
│   │   ├── executor.rs  # Query execution
│   │   └── providers/   # Default provider implementations
│   │       ├── ripgrep.rs
│   │       ├── fs.rs
│   │       └── metadata.rs
│   └── Cargo.toml
│
└── fql/               # Public facade
    ├── src/
    │   ├── lib.rs      # Re-exports and convenience API
    │   ├── builder.rs  # Query builder
    │   └── examples/   # Usage examples
    └── Cargo.toml
```

## Adding a New Feature

### 1. Add a New Query Operator

**Example:** Adding a `line:` operator to filter by line count

1. **Update common types** (`fql-common/src/ast.rs`):
```rust
pub enum FieldName {
    Path,
    Content,
    Size,
    Modified,
    Line,  // New operator
}
```

2. **Add parser support** (`fql-core/src/parser.rs`):
```rust
fn parse_field(&mut self) -> Result<FieldExpr> {
    match self.current_token.value.as_str() {
        "line" => self.parse_line_expr(),
        // ... other fields
    }
}
```

3. **Add provider support** (`fql-spi/src/metadata.rs`):
```rust
pub trait MetadataProvider {
    fn get_line_count(&self, path: &Path) -> Result<usize>;
}
```

4. **Implement in executor** (`fql-core/src/executor.rs`):
```rust
fn evaluate_line_filter(&self, expr: &FieldExpr) -> Result<Vec<PathBuf>> {
    let provider = self.metadata_provider();
    // Implementation
}
```

5. **Add tests** (`fql-core/tests/line_filter.rs`):
```rust
#[test]
fn test_line_filter() {
    let query = "line:>100";
    let results = execute_query(query)?;
    // Assertions
}
```

### 2. Add a New Backend Provider

**Example:** Adding a custom search provider

1. **Implement the SPI trait** (`your-provider/src/lib.rs`):
```rust
use fql_spi::ContentSearchProvider;

pub struct CustomSearchProvider {
    // Configuration
}

impl ContentSearchProvider for CustomSearchProvider {
    fn search(&self, query: &str, paths: &[PathBuf]) -> Result<Vec<SearchResult>> {
        // Implementation
    }
}
```

2. **Register with executor**:
```rust
let engine = QueryEngine::builder()
    .content_provider(CustomSearchProvider::new())
    .build();
```

## Code Style

### Naming Conventions

- **Types:** `PascalCase` (e.g., `ASTNode`, `QueryEngine`)
- **Functions:** `snake_case` (e.g., `parse_query`, `execute_search`)
- **Constants:** `SCREAMING_SNAKE_CASE` (e.g., `MAX_RESULTS`, `DEFAULT_TIMEOUT`)
- **Modules:** `snake_case` (e.g., `query_parser`, `result_stream`)

### Error Handling

Use the `Result` type with descriptive error messages:

```rust
use fql_common::error::{FqlError, Result};

fn parse_field(input: &str) -> Result<FieldExpr> {
    if input.is_empty() {
        return Err(FqlError::ParseError("Empty field name".to_string()));
    }
    // ...
}
```

### Documentation

All public APIs must have doc comments:

```rust
/// Parses an FQL query string into an AST.
///
/// # Arguments
///
/// * `query` - The FQL query string to parse
///
/// # Returns
///
/// * `Ok(ASTNode)` - The parsed AST
/// * `Err(FqlError)` - Parse error with details
///
/// # Examples
///
/// ```
/// use fql::parse_query;
///
/// let ast = parse_query("path:src/*.rs")?;
/// ```
pub fn parse_query(query: &str) -> Result<ASTNode> {
    // Implementation
}
```

## Testing Strategy

### Unit Tests

Test individual components in isolation:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize_simple_query() {
        let input = "path:*.rs";
        let tokens = tokenize(input).unwrap();
        assert_eq!(tokens.len(), 3);
        assert_eq!(tokens[0].kind, TokenKind::Identifier);
    }
}
```

### Integration Tests

Test component interactions:

```rust
// tests/integration_test.rs
use fql::{QueryEngine, parse_query};

#[test]
fn test_end_to_end_search() {
    let query = "path:src/*.rs AND content:pub";
    let engine = QueryEngine::default();
    let results = engine.execute(query).unwrap();
    assert!(!results.is_empty());
}
```

### Property-Based Tests

Use `proptest` for property-based testing:

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_parse_roundtrip(query in "[a-z]+:[*\\.a-z]+") {
        let ast = parse_query(&query).unwrap();
        let reconstructed = ast.to_string();
        assert_eq!(parse_query(&reconstructed).unwrap(), ast);
    }
}
```

## Performance Considerations

1. **Lazy evaluation** - Don't compute results until needed
2. **Streaming** - Return results incrementally
3. **Query optimization** - Reorder operations for efficiency
4. **Caching** - Cache expensive computations
5. **Parallel execution** - Use `rayon` for parallel searches

## Common Tasks

### Running Tests
```bash
cargo test --workspace
```

### Running Benchmarks
```bash
cargo bench --workspace
```

### Checking Code Coverage
```bash
cargo tarpaulin --workspace --out Html
```

### Linting
```bash
cargo clippy --workspace -- -D warnings
```

### Formatting
```bash
cargo fmt --all
```

## Resources

- [Rust Book](https://doc.rust-lang.org/book/)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [ripgrep Source](https://github.com/BurntSushi/ripgrep) - Excellent reference for file searching
- [pest Parser](https://pest.rs/) - Alternative parsing approach

## Getting Help

- Open an issue on GitHub
- Ask in the project Discord/Slack
- Review existing code and tests for examples
