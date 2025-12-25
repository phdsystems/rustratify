# swe-testspy Testing Strategy

## Test Categories

### Unit Tests
Located inline in each source module. Test individual functions in isolation.

**Coverage:**
- `types.rs` - TestType behavior, MockViolation creation
- `classifier.rs` - File classification by name and path
- `detector.rs` - Pattern matching for each mock type
- `scanner.rs` - File walking and filtering
- `reporter.rs` - Output format generation

### Integration Tests
Located in `tests/detection_test.rs`. Test the full scan pipeline with fixture files.

**Scenarios:**
- Scan directory with mixed test types
- Violation detection in integration tests
- No violations in unit tests
- Gitignore respect
- Multiple file formats

## Running Tests

```bash
# All tests
cargo test -p swe-testspy

# Unit tests only
cargo test -p swe-testspy --lib

# Integration tests only
cargo test -p swe-testspy --test detection_test

# With output
cargo test -p swe-testspy -- --nocapture
```

## Test Fixtures

Integration tests use `tempfile` to create temporary test fixtures:

```rust
use tempfile::TempDir;

#[test]
fn test_scan() {
    let temp = TempDir::new().unwrap();

    // Create test file
    let path = temp.path().join("api_integration.rs");
    std::fs::write(&path, "use mockall::mock;").unwrap();

    // Run scan
    let scanner = Scanner::new();
    let result = scanner.scan(temp.path());

    // Assert
    assert!(result.has_violations());
}
```

## Mock Detection Test Cases

### Rust Patterns
| Pattern | Should Detect |
|---------|---------------|
| `use mockall::{mock, predicate::*};` | YES |
| `use mockall;` | YES |
| `mock! { pub Service {} }` | YES |
| `MockService::new()` | YES |
| `MockRepo::default()` | YES |
| `.expect_get()` | YES |
| `// use mockall::mock;` | NO (comment)* |
| `"use mockall::mock"` | NO (string)* |

*Comment/string detection is best-effort with regex.

### TypeScript Patterns
| Pattern | Should Detect |
|---------|---------------|
| `import { mock } from 'bun:test'` | YES |
| `mock.module('@tauri-apps/api')` | YES |
| `jest.mock('./module')` | YES |
| `vi.mock('./module')` | YES |
| `// mock.module()` | NO (comment)* |

## Test File Classification Cases

| File Path | Expected Type |
|-----------|---------------|
| `foo_unit.rs` | Unit |
| `foo_integration.rs` | Integration |
| `foo_e2e.rs` | E2E |
| `foo_contract.rs` | Contract |
| `tests/integration/foo.rs` | Integration |
| `tests/e2e/foo.rs` | E2E |
| `src/lib_test.rs` | Unit |
| `foo.test.ts` | Unit |
| `foo.spec.js` | Unit |

## Coverage Goals

| Module | Target |
|--------|--------|
| types.rs | 100% |
| classifier.rs | 95% |
| detector.rs | 90% |
| scanner.rs | 80% |
| reporter.rs | 70% |

## Continuous Integration

Tests run in CI via:
```yaml
- name: Test swe-testspy
  run: cargo test -p swe-testspy
```

Linting:
```yaml
- name: Lint swe-testspy
  run: cargo clippy -p swe-testspy -- -D warnings
```
