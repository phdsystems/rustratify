# swe-testspy

Test enforcement tool that detects mock usage violations in integration and contract tests.

## Overview

`swe-testspy` enforces testing best practices by detecting when mocking frameworks are used in test types where mocks are prohibited. This ensures integration tests use real services and contract tests validate actual type boundaries.

## Rules Enforced

| Test Type   | Mocks Allowed | Patterns |
|-------------|---------------|----------|
| Unit        | YES           | `*_unit.rs`, `src/**/*_test.rs` |
| Integration | NO            | `*_integration.rs`, `tests/integration/**` |
| E2E         | YES (fixtures)| `*_e2e.rs`, `tests/e2e/**` |
| Contract    | NO            | `*_contract.rs`, `*_contracts.rs` |

## Installation

```bash
cargo install --path crates/swe-testspy
```

## Usage

### Scan for Violations

```bash
# Scan current directory
swe-testspy scan

# Scan specific directory
swe-testspy scan ./my-project

# JSON output for CI
swe-testspy scan --output json

# GitHub Actions annotations
swe-testspy scan --output github

# Fail CI if violations found
swe-testspy scan --strict
```

### List Test Files

```bash
# List all test files
swe-testspy list

# Filter by test type
swe-testspy list --test-type integration
```

### Show Statistics

```bash
swe-testspy stats
```

## Mock Patterns Detected

### Rust
- `use mockall::*` imports
- `mock! {}` macro invocations
- `MockService::new()` instantiations
- `.expect_*()` method calls

### TypeScript/JavaScript
- `import { mock } from 'bun:test'`
- `mock.module()` calls
- `jest.mock()` calls
- `vi.mock()` calls

## CI Integration

### GitHub Actions

```yaml
- name: Check for mock violations
  run: swe-testspy scan --output github --strict
```

### Pre-commit Hook

```bash
#!/bin/bash
swe-testspy scan --strict
```

## Output Formats

### Terminal (default)
```
VIOLATION: Mock in integration test
  File: tests/api_integration.rs:7:1
  Pattern: mockall import

    7 | use mockall::{mock, predicate::*};
       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

Summary: 1 violation found
```

### JSON
```json
{
  "violations": [...],
  "summary": { "violations_found": 1 }
}
```

### GitHub Actions
```
::error file=tests/api_integration.rs,line=7::Mock in integration test: mockall import
```

## Library Usage

```rust
use swe_testspy::{Scanner, OutputFormat, reporter};
use std::path::Path;

let scanner = Scanner::new();
let result = scanner.scan(Path::new("."));

if result.has_violations() {
    reporter::report(&result, OutputFormat::Terminal)?;
}
```

## License

Proprietary - Software Engineering Lab Pty Ltd
