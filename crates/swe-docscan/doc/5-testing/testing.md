# swe-docscan Testing Strategy

> **TLDR:** swe-docscan uses a comprehensive testing approach with 29 unit tests embedded in source files and extensive integration tests in the tests/ directory, ensuring reliable documentation scanning functionality.

## Table of Contents
- [Test Organization](#test-organization)
- [Unit Tests](#unit-tests)
- [Integration Tests](#integration-tests)
- [Test Fixtures](#test-fixtures)
- [Running Tests](#running-tests)
- [Writing New Tests](#writing-new-tests)

## Test Organization

The swe-docscan testing strategy follows Rust best practices with a clear separation between unit and integration tests:

```
crates/swe-docscan/docscan-core/
├── src/
│   ├── scanner.rs       # Contains unit tests (17 tests)
│   ├── service.rs       # Contains unit tests (3 tests)
│   ├── validator.rs     # Contains unit tests (6 tests)
│   └── cache.rs         # Contains unit tests (3 tests)
└── tests/
    ├── integration_tests.rs    # Test entry point
    ├── integration/
    │   ├── mod.rs              # Module declarations
    │   ├── scanner_test.rs     # Scanner integration tests (14 tests)
    │   └── service_test.rs     # Service integration tests (13 tests)
    └── fixtures/
        ├── valid-project/      # Complete, valid documentation
        ├── missing-docs/       # Missing required files
        └── folder-violations/  # Invalid folder structure
```

### Why This Structure?

- **Unit tests in source files**: Fast, focused tests for individual functions and methods
- **Integration tests in tests/**: Slower, comprehensive tests using real filesystem structures
- **Test fixtures**: Reusable project structures for consistent testing

## Unit Tests

Unit tests are embedded directly in source files using Rust's `#[cfg(test)]` modules. These tests focus on individual components in isolation.

### Coverage by Module

#### scanner.rs (17 tests)
Tests for the `FileSystemScanner` implementation:
- `test_detect_modules`: Module detection in crates/ directory
- `test_check_file_exists`: File validation with TLDR/TOC checking
- `test_check_file_missing`: Missing file handling
- `test_full_scan`: End-to-end scan with temporary filesystem
- `test_folder_violations`: SDLC folder structure validation
- `test_folder_violations_disabled`: Configuration flag testing

**Example:**
```rust
#[test]
fn test_detect_modules() {
    let temp = tempdir().unwrap();
    let project_path = temp.path();

    // Create module structure
    fs::create_dir_all(project_path.join("crates/module-a")).unwrap();
    create_test_file(&project_path.join("crates/module-a/Cargo.toml"), "...");

    let scanner = FileSystemScanner::new();
    let modules = scanner.detect_modules(project_path, &config).unwrap();

    assert_eq!(modules.len(), 1);
}
```

#### service.rs (3 tests)
Tests for the `DocscanService` implementation:
- `test_service_scan`: Basic service functionality
- `test_service_not_found`: Error handling for missing paths
- `test_service_invalidate_cache`: Cache invalidation behavior

#### validator.rs (6 tests)
Tests for the `MarkdownValidator` implementation:
- `test_validate_with_tldr`: TLDR detection
- `test_validate_without_tldr`: Missing TLDR detection
- `test_validate_with_toc`: Table of Contents detection
- `test_section_counting`: H2 header counting

#### cache.rs (3 tests)
Tests for the `ScanCache` implementation:
- `test_cache_get_set`: Basic cache operations
- `test_cache_invalidate`: Cache invalidation
- `test_cache_thread_safety`: Concurrent access handling

**Total Unit Tests: 29**

## Integration Tests

Integration tests verify end-to-end functionality using real filesystem structures. These tests are located in `tests/integration/` and use test fixtures for consistent scenarios.

### scanner_test.rs (14 tests)

Tests `FileSystemScanner` with real filesystem structures:

- `test_detect_modules_in_real_crates_directory`: Module detection in fixtures
- `test_detect_multiple_modules`: Multiple module handling
- `test_validate_tldr_in_real_markdown`: TLDR validation on real files
- `test_validate_toc_in_real_markdown`: TOC validation on real files
- `test_missing_tldr_detection`: Missing TLDR detection
- `test_folder_violations_outside_sdlc`: Detect folders outside SDLC structure
- `test_folder_violations_unauthorized_subfolder`: Detect unauthorized subfolders
- `test_full_scan_with_valid_project`: Complete scan of valid project
- `test_full_scan_with_missing_docs`: Complete scan with missing documentation
- `test_scanner_caching`: Cache behavior verification
- `test_custom_config_integration`: Custom configuration support
- `test_folder_validation_can_be_disabled`: Configuration flag testing

**Example:**
```rust
#[test]
fn test_detect_modules_in_real_crates_directory() {
    let project_path = fixture_path("valid-project");
    let scanner = FileSystemScanner::new();
    let config = DocumentationConfig::default();

    let modules = scanner.detect_modules(&project_path, &config)
        .expect("Module detection should succeed");

    assert_eq!(modules.len(), 1, "Should detect exactly one module");
    assert_eq!(modules[0].name, "test-mod");
}
```

### service_test.rs (13 tests)

Tests `DocscanService` with async operations and caching:

- `test_service_scan_valid_project`: Basic service scan
- `test_service_scan_with_custom_config`: Custom configuration
- `test_service_error_on_nonexistent_path`: Error handling
- `test_service_caching_behavior`: Cache consistency
- `test_service_is_scanned_tracking`: Scan state tracking
- `test_service_get_cached_report`: Cache retrieval
- `test_service_with_missing_docs_project`: Scanning projects with issues
- `test_service_with_folder_violations`: Violation detection
- `test_service_scan_project_with_config`: Per-scan configuration
- `test_service_multiple_scans_different_projects`: Multi-project handling
- `test_service_invalidate_specific_project`: Selective cache invalidation

**Example:**
```rust
#[tokio::test]
async fn test_service_caching_behavior() {
    let project_path = fixture_path("valid-project");
    let service = DocscanService::new();

    let report1 = service.scan_project(&path_str).await.unwrap();
    let report2 = service.scan_project(&path_str).await.unwrap();

    assert_eq!(report1.scan_timestamp, report2.scan_timestamp,
        "Cached scans should have identical timestamps");
}
```

**Total Integration Tests: 27**

## Test Fixtures

Test fixtures provide realistic project structures for integration testing. Each fixture represents a specific scenario.

### valid-project/
A complete, compliant project with all required documentation.

**Structure:**
```
valid-project/
├── README.md                          # With TLDR
├── doc/
│   ├── overview.md                    # With TLDR and TOC
│   └── 3-design/
│       └── architecture.md            # With TLDR and TOC
└── crates/
    └── test-mod/
        ├── Cargo.toml                 # Module marker
        ├── README.md                  # With TLDR and TOC
        └── doc/
            ├── overview.md            # With TLDR
            └── 3-design/
                └── architecture.md    # With TLDR and TOC
```

**Purpose:** Test successful scans, verify TLDR/TOC detection, ensure module discovery works correctly.

### missing-docs/
A project missing several required documentation files.

**Structure:**
```
missing-docs/
├── README.md                          # With TLDR
├── doc/                               # Empty (missing overview.md, etc.)
└── crates/
    └── incomplete-mod/
        ├── Cargo.toml
        └── README.md                  # WITHOUT TLDR
```

**Purpose:** Test missing file detection, TLDR validation, compliance percentage calculation.

### folder-violations/
A project with invalid folder structure.

**Structure:**
```
folder-violations/
├── README.md
├── doc/
│   ├── misc/                          # Violation: Outside SDLC structure
│   │   └── .gitkeep
│   └── 3-design/
│       └── tmp/                       # Violation: Unauthorized subfolder
│           └── .gitkeep
└── crates/
    └── violation-mod/
        └── Cargo.toml
```

**Purpose:** Test folder violation detection for:
- Folders outside SDLC structure (1-requirements, 2-planning, etc.)
- Unauthorized subfolders (not in adr, papers, guides, uxui)
- Nested folders (too deep in structure)

## Running Tests

### Run All Tests
```bash
cd crates/swe-docscan
cargo test -p docscan-core
```

### Run Only Unit Tests
Unit tests are fast and run by default:
```bash
cargo test -p docscan-core --lib
```

### Run Only Integration Tests
Integration tests use fixtures and are more comprehensive:
```bash
cargo test -p docscan-core --test integration_tests
```

### Run Specific Test
```bash
# Run a specific unit test
cargo test -p docscan-core test_detect_modules

# Run a specific integration test
cargo test -p docscan-core test_scanner_caching
```

### Run Tests with Output
```bash
# Show println! output
cargo test -p docscan-core -- --nocapture

# Show test names as they run
cargo test -p docscan-core -- --show-output
```

### Run Tests in Parallel
Cargo runs tests in parallel by default:
```bash
cargo test -p docscan-core
```

To run sequentially (useful for debugging):
```bash
cargo test -p docscan-core -- --test-threads=1
```

## Writing New Tests

### Adding Unit Tests

Add tests to the same file as the code being tested:

```rust
// In src/scanner.rs

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_new_feature() {
        // Arrange
        let scanner = FileSystemScanner::new();
        let temp = tempdir().unwrap();

        // Act
        let result = scanner.some_method(temp.path());

        // Assert
        assert!(result.is_ok());
    }
}
```

### Adding Integration Tests

Add tests to the appropriate file in `tests/integration/`:

```rust
// In tests/integration/scanner_test.rs

#[test]
fn test_new_scanner_feature() {
    let project_path = fixture_path("valid-project");
    let scanner = FileSystemScanner::new();
    let config = DocumentationConfig::default();

    let result = scanner.new_method(&project_path, &config)
        .expect("Should succeed");

    assert_eq!(result.some_field, expected_value);
}
```

### Adding New Fixtures

Create a new fixture directory when testing new scenarios:

1. Create the directory structure:
```bash
mkdir -p tests/fixtures/my-fixture/{doc,crates/mod-name}
```

2. Add necessary files (README.md, Cargo.toml, etc.)

3. Use in tests:
```rust
#[test]
fn test_with_new_fixture() {
    let project_path = fixture_path("my-fixture");
    // ... test code
}
```

### Async Tests

For service tests, use `#[tokio::test]`:

```rust
#[tokio::test]
async fn test_async_feature() {
    let service = DocscanService::new();
    let result = service.scan_project("/path").await;
    assert!(result.is_ok());
}
```

### Test Naming Convention

Follow the naming pattern `test_<what>_<condition>`:
- `test_detect_modules_in_real_crates_directory`
- `test_service_error_on_nonexistent_path`
- `test_folder_violations_unauthorized_subfolder`

Integration test files should be named `*_test.rs`:
- `scanner_test.rs`
- `service_test.rs`
