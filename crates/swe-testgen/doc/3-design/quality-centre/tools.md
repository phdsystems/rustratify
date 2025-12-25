# Code Quality Tools

This document covers the tools available for ensuring code quality in swe-testgen.

## Standard Rust Tooling

### Compiler (`rustc`)

**What it catches:**
- Type errors
- Lifetime violations
- Ownership issues
- Feature flag misconfigurations

**What it misses:**
- Parser correctness
- Generated code validity
- AI response quality

### Clippy

```bash
cargo clippy -p swe-testgen-core --all-targets -- -D warnings
```

**What it catches:**
- Common mistakes and idioms
- Some performance issues
- Code style violations

### Feature Flag Testing

```bash
# Test default features
cargo test -p swe-testgen-core

# Test all languages
cargo test -p swe-testgen-core --features all-languages

# Test specific language
cargo test -p swe-testgen-core --features rust
```

## Parser-Specific Tools

### tree-sitter CLI

For debugging parser queries:

```bash
# Install tree-sitter CLI
npm install -g tree-sitter-cli

# Parse a file
tree-sitter parse sample.ts

# Test a query
tree-sitter query queries/functions.scm sample.ts
```

### Grammar Validation

Each language grammar can be tested independently:

```rust
#[test]
fn test_typescript_parser() {
    let mut parser = Parser::new();
    parser.set_language(tree_sitter_typescript::language_typescript())
        .expect("Failed to load TypeScript grammar");

    let tree = parser.parse("function foo() {}", None)
        .expect("Failed to parse");

    assert!(!tree.root_node().has_error());
}
```

## Test Generation Validation

### Syntax Validation

Generated tests should be parseable:

```rust
fn validate_generated_test(code: &str, language: &str) -> bool {
    let mut parser = Parser::new();
    parser.set_language(get_language(language)).ok()?;

    let tree = parser.parse(code, None)?;
    !tree.root_node().has_error()
}
```

### Integration Testing

Test against real codebases:

```bash
# Run against sample project
cargo run --example generate_tests -- --path ./samples/typescript-project
```

## CI Pipeline

```yaml
- name: Check (default features)
  run: cargo check -p swe-testgen-core

- name: Check (all languages)
  run: cargo check -p swe-testgen-core --features all-languages

- name: Clippy
  run: cargo clippy -p swe-testgen-core --features all-languages -- -D warnings

- name: Test
  run: cargo test -p swe-testgen-core --features all-languages

- name: Doc
  run: cargo doc -p swe-testgen-core --no-deps
```

## Detection Gaps

| Issue | Static Analysis | Runtime | Code Review |
|-------|-----------------|---------|-------------|
| Type errors | ✅ | ✅ | ✅ |
| Wrong node types | ❌ | ✅ | ✅ |
| Invalid generated code | ❌ | ⚠️ | ✅ |
| Poor test quality | ❌ | ❌ | ✅ |
| Missing edge cases | ❌ | ❌ | ✅ |

## Recommended Practices

### Parser Development

1. Start with official tree-sitter grammar examples
2. Test with edge cases (empty files, syntax errors)
3. Validate against large real-world files
4. Document supported constructs

### Test Generation

1. Always validate generated syntax
2. Include sample inputs/outputs in tests
3. Test with different frameworks
4. Monitor generation time

### Memory Safety

tree-sitter is a C library, so:

```bash
# Run with AddressSanitizer
RUSTFLAGS="-Z sanitizer=address" cargo test -p swe-testgen-core

# Check for memory leaks
cargo valgrind test -p swe-testgen-core
```

## Summary

| Tool | Purpose | When to Use |
|------|---------|-------------|
| `rustc` | Type safety | Always |
| `clippy` | Idioms | Pre-commit |
| `tree-sitter CLI` | Query debugging | Parser development |
| `cargo test --features` | Feature coverage | CI |
| ASAN/Valgrind | Memory safety | Release prep |
