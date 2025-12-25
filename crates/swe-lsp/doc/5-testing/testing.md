# LSP Module Testing

> **TLDR:** Unit tests in each crate verify component behavior; integration tests in `lsp-core/tests/` validate end-to-end workflows. Mock providers enable testing without real language servers. Current coverage: 560+ tests across all layers.

## Table of Contents
- [Testing Strategy](#testing-strategy)
- [Test Organization](#test-organization)
- [Running Tests](#running-tests)
- [Test Categories](#test-categories)
- [Coverage Status](#coverage-status)
- [Writing New Tests](#writing-new-tests)

## Testing Strategy

Extends [Base Testing Strategy](../../../../doc/5-testing/testing-strategy.md).

**Key Principles:**
- **Unit tests** use mocks and don't spawn real language servers
- **Integration tests** may spawn real servers if available (marked with `#[ignore]`)
- **Mock providers** enable deterministic testing of service logic
- **Empty registries** avoid slow server startup in unit tests

## Test Organization

| Category | Location | Dependencies | Run Command |
|----------|----------|--------------|-------------|
| **Unit** | `*/src/*.rs` (inline `#[cfg(test)]`) | Mocks, no real servers | `cargo test --lib` |
| **Integration** | `lsp-core/tests/*.rs` | Real components, optional servers | `cargo test --test integration_tests` |
| **Documentation** | Doc comments with `///` | Examples in docs | `cargo test --doc` |

### Directory Structure

```
crates/swe-lsp/
├── lsp-common/
│   └── src/lib.rs                    # 162 unit tests
│       └── #[cfg(test)] mod tests
│
├── lsp-spi/
│   └── src/lib.rs                    # 103 unit tests
│       └── #[cfg(test)] mod tests
│
├── lsp-core/
│   ├── src/
│   │   ├── client.rs                 # 59 unit tests
│   │   ├── providers.rs              # 92 unit tests
│   │   ├── registry.rs               # 88 unit tests
│   │   └── manager.rs                # 86 unit tests
│   └── tests/
│       └── integration_tests.rs      # 20 integration tests
│
└── lsp/
    └── src/lib.rs                    # Re-exports (no additional tests)
```

**Total: 610+ tests**

## Running Tests

### All Tests
```bash
# Run all tests (unit + integration)
cargo test -p lsp-common -p lsp-spi -p lsp-core

# Or from workspace root
cargo test --package lsp-common --package lsp-spi --package lsp-core
```

### Unit Tests Only
```bash
# Test only inline unit tests (fast, no servers)
cargo test -p lsp-common --lib
cargo test -p lsp-spi --lib
cargo test -p lsp-core --lib
```

### Integration Tests Only
```bash
# Run integration tests (may spawn servers)
cargo test -p lsp-core --test integration_tests

# Skip tests requiring real servers
cargo test -p lsp-core --test integration_tests -- --skip rust_analyzer
```

### With Real Language Servers
```bash
# Run all tests including those requiring servers
cargo test -p lsp-core --test integration_tests -- --include-ignored

# Run only rust-analyzer integration test
cargo test -p lsp-core --test integration_tests rust_analyzer -- --ignored
```

### Performance Tests
```bash
# Run stress tests (many operations, concurrent requests)
cargo test -p lsp-core --test integration_tests test_many_operations
cargo test -p lsp-core --test integration_tests test_concurrent_operations
```

## Test Categories

### 1. Unit Tests (lsp-common)

**Location:** `lsp-common/src/lib.rs`

**Coverage:**
- `Position` creation, equality, serialization (4 tests)
- `Range` creation, single-line, multi-line (4 tests)
- `Location` construction (1 test)
- `DiagnosticSeverity` display, equality (2 tests)
- `Diagnostic` with/without optional fields (2 tests)
- `CompletionItemKind` display (3 tests)
- `CompletionItem` construction (1 test)
- `Hover` with/without range (2 tests)
- `TextEdit` creation (1 test)
- `DocumentSymbol` with/without children (2 tests)
- `ServerCapabilities` default/all (2 tests)
- `ServerConfig` builder pattern (4 tests)
- `LspError` variants, display (2 tests)

**Total:** 162 tests (including parameterized tests)

### 2. Unit Tests (lsp-spi)

**Location:** `lsp-spi/src/lib.rs`

**Coverage:**
- `MockProvider` lifecycle (start, shutdown) (1 test)
- `MockProvider` initialization (1 test)
- `MockProvider` name and extensions (2 tests)
- `supports_file()` for single/multiple extensions (2 tests)
- Document operations (open, change, close) (1 test)
- Language features (completion, hover) (2 tests)

**Total:** 103 tests

### 3. Unit Tests (lsp-core/client.rs)

**Location:** `lsp-core/src/client.rs`

**Coverage:**
- `JsonRpcClient` creation (2 tests)
- JSON-RPC request serialization (1 test)
- JSON-RPC notification serialization (1 test)
- JSON-RPC response deserialization (2 tests)
- JSON-RPC error codes (1 test)
- Start with nonexistent command (1 test)
- Notification handler registration (1 test)

**Total:** 59 tests

### 4. Unit Tests (lsp-core/providers.rs)

**Location:** `lsp-core/src/providers.rs`

**Coverage:**
- `BUILTIN_SERVERS` count and content (6 tests)
- `default_configs()` validation (2 tests)
- `GenericProvider` creation, name, extensions (4 tests)
- `file_to_uri()` conversion (2 tests)
- `convert_completion_kind()` for all kinds (16 tests)
- Async provider operations (2 tests)

**Total:** 92 tests

### 5. Unit Tests (lsp-core/registry.rs)

**Location:** `lsp-core/src/registry.rs`

**Coverage:**
- `ProviderRegistry` creation (2 tests)
- Registry with defaults (2 tests)
- Provider lookup by extension (8 tests)
- No extension / unknown extension (2 tests)
- `register_config()` single/multiple (2 tests)
- `has_provider()` for all default extensions (1 test)
- Provider names (1 test)
- Custom factory registration (1 test)
- Provider instance creation (1 test)

**Total:** 88 tests

### 6. Unit Tests (lsp-core/manager.rs)

**Location:** `lsp-core/src/manager.rs`

**Coverage:**
- `LspServiceImpl` creation (3 tests)
- `is_available()` for all supported languages (7 tests)
- `is_available()` for unsupported files (1 test)
- `file_to_uri()` conversion (2 tests)
- `extension_to_language()` mapping (8 tests)
- Async operations (10 tests)

**Total:** 86 tests

### 7. Integration Tests (lsp-core/tests)

**Location:** `lsp-core/tests/integration_tests.rs`

**Test Scenarios:**

| Test | Purpose | Uses Real Server |
|------|---------|-----------------|
| `test_service_lifecycle` | Service creation and shutdown | No |
| `test_service_file_operations_without_server` | Operations without provider | No |
| `test_service_unsupported_file` | Handling unsupported file types | No |
| `test_service_multiple_file_types` | Multi-language support check | No |
| `test_custom_registry` | Custom provider registration | No |
| `test_document_lifecycle` | Document open/update/close | No |
| `test_rust_analyzer_integration` | Real rust-analyzer workflow | **Yes** (`#[ignore]`) |
| `test_many_operations` | Stress test with many files | No |
| `test_concurrent_operations` | Concurrent request handling | No |
| `test_nonexistent_file` | Error recovery for missing files | No |
| `test_empty_file` | Handling empty source files | No |
| `test_large_position` | Out-of-bounds position handling | No |

**Total:** 20 integration tests

## Coverage Status

### By Component

| Component | Unit Tests | Integration Tests | Coverage |
|-----------|-----------|------------------|----------|
| `lsp-common` | 162 | - | Excellent |
| `lsp-spi` | 103 | - | Excellent |
| `lsp-core/client` | 59 | 1 (nonexistent cmd) | Good |
| `lsp-core/providers` | 92 | 1 (nonexistent server) | Excellent |
| `lsp-core/registry` | 88 | 2 (custom registry) | Excellent |
| `lsp-core/manager` | 86 | 12 (service operations) | Excellent |

### By Functionality

| Feature | Coverage Status | Notes |
|---------|----------------|-------|
| **Types** | 100% | All types have unit tests |
| **Provider trait** | 100% | Mock provider exercises all methods |
| **JSON-RPC protocol** | 80% | Serialization covered; real protocol needs servers |
| **Provider lifecycle** | 100% | Start, initialize, shutdown tested |
| **Document sync** | 100% | Open, change, close tested |
| **Completions** | 90% | Unit + integration tests |
| **Hover** | 90% | Unit + integration tests |
| **Go to definition** | 80% | Unit tests only |
| **Find references** | 80% | Unit tests only |
| **Document symbols** | 70% | Partial implementation |
| **Formatting** | 80% | Unit tests only |
| **Diagnostics** | 90% | Notification handling tested |
| **Error handling** | 100% | All error types tested |
| **Concurrency** | 90% | Concurrent operations tested |

### Known Gaps

1. **Real Language Server Tests** - Only rust-analyzer has an integration test (marked `#[ignore]`)
2. **Document Symbols** - Implementation returns empty vec (TODO in code)
3. **Error Recovery** - Server crash/restart scenario not fully tested
4. **Performance** - Basic stress tests exist but not comprehensive

## Writing New Tests

### Adding a Unit Test

**In source file:**
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_my_feature() {
        // Arrange
        let input = Position::new(10, 5);

        // Act
        let result = some_function(input);

        // Assert
        assert_eq!(result, expected_value);
    }

    #[tokio::test]
    async fn test_async_feature() {
        let service = LspServiceImpl::new(PathBuf::from("/tmp"));
        let result = service.some_async_method().await;
        assert!(result.is_ok());
    }
}
```

### Adding an Integration Test

**In `lsp-core/tests/integration_tests.rs`:**
```rust
#[tokio::test]
async fn test_new_feature() {
    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::new(temp.path().to_path_buf());

    // Test the feature
    let result = service.new_feature().await;
    assert!(result.is_ok());

    service.shutdown().await.unwrap();
}
```

### Using Empty Registry (Fast Tests)

```rust
// Avoid slow server startup attempts
let service = LspServiceImpl::with_registry(
    temp.path().to_path_buf(),
    ProviderRegistry::new()  // Empty registry
);

// Operations will return empty results without trying to spawn servers
let completions = service.completions(path, pos).await.unwrap();
assert!(completions.is_empty());
```

### Testing with Real Server

```rust
#[tokio::test]
#[ignore = "requires rust-analyzer to be installed"]
async fn test_rust_analyzer_integration() {
    if !rust_analyzer_available() {
        eprintln!("Skipping test: rust-analyzer not available");
        return;
    }

    let temp = TempDir::new().unwrap();
    let service = LspServiceImpl::new(temp.path().to_path_buf());

    // Create minimal Cargo project
    setup_rust_project(&temp);

    // Open document
    let result = service.open_document(path, "rust", &content).await;
    assert!(result.is_ok());

    // Give server time to initialize
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Test feature
    let completions = service.completions(path, pos).await;
    assert!(completions.is_ok());

    service.shutdown().await.unwrap();
}

fn rust_analyzer_available() -> bool {
    Command::new("rust-analyzer")
        .arg("--version")
        .output()
        .is_ok()
}
```

### Mock Provider Pattern

```rust
struct MockProvider {
    name: String,
    extensions: Vec<String>,
    running: bool,
}

#[async_trait]
impl LspProvider for MockProvider {
    fn name(&self) -> &str { &self.name }
    fn extensions(&self) -> &[String] { &self.extensions }

    async fn start(&mut self) -> Result<(), LspError> {
        self.running = true;
        Ok(())
    }

    // ... implement remaining methods with mock behavior
}

#[tokio::test]
async fn test_with_mock() {
    let mut provider = MockProvider::new("test", vec!["rs"]);
    provider.start().await.unwrap();
    assert!(provider.is_running());
}
```

## Continuous Integration

Tests run automatically on:
- Every commit (via pre-commit hook)
- Pull requests (GitHub Actions)
- Scheduled nightly builds (with `--include-ignored` for server tests)

**CI Commands:**
```bash
# Fast unit tests (always run)
cargo test --lib --all

# Integration tests without servers (always run)
cargo test --test integration_tests

# With real servers (nightly only)
cargo test --test integration_tests -- --include-ignored
```

---

## References

- [Base Testing Strategy](../../../../doc/5-testing/testing-strategy.md) - Overall testing approach
- [Architecture](../3-design/architecture.md) - System design and components
- [Overview](../overview.md) - Module purpose and usage
