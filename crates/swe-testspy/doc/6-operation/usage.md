# swe-testspy User Guide

## Quick Start

```bash
# Install
cargo install --path crates/swe-testspy

# Scan your project
cd my-project
swe-testspy scan
```

## Understanding Results

When violations are found, you'll see output like:

```
VIOLATION: Mock in integration test
  File: tests/api_integration.rs:7:1
  Pattern: mockall import

    7 | use mockall::{mock, predicate::*};
       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

Summary: 1 violation found
```

This tells you:
- **File**: Where the violation occurred
- **Pattern**: What type of mock usage was detected
- **Snippet**: The actual code that triggered the violation

## Fixing Violations

### Option 1: Use Real Services
Replace mock with actual implementation:

```rust
// Before (violation)
let service = MockDatabase::new();

// After (compliant)
let service = TestDatabase::new("test.db");
```

### Option 2: Reclassify the Test
If the test should actually be a unit test, rename it:

```bash
# Rename to unit test
mv tests/api_integration.rs tests/api_unit.rs
```

### Option 3: Move to E2E
If fixtures are appropriate, move to E2E:

```bash
mv tests/api_integration.rs tests/e2e/api_e2e.rs
```

## CI Integration

### GitHub Actions

```yaml
name: Test
on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Check for mock violations
        run: cargo run -p swe-testspy -- scan --output github --strict
```

The `--output github` flag produces annotations that appear inline in PR diffs.

### Pre-commit Hook

Create `.git/hooks/pre-commit`:

```bash
#!/bin/bash
set -e

# Run testspy on changed test files
cargo run -p swe-testspy -- scan --strict

echo "Mock violation check passed"
```

Make it executable:
```bash
chmod +x .git/hooks/pre-commit
```

## Configuration

### Ignoring Directories

Use `.gitignore` to exclude directories from scanning:

```gitignore
# .gitignore
vendor/
third_party/
```

### Custom Scan Depth

Limit traversal depth for large monorepos:

```bash
swe-testspy scan --max-depth 3
```

### Including Hidden Files

To scan hidden directories:

```bash
swe-testspy scan --hidden
```

## Troubleshooting

### False Positives

If a pattern is detected in a comment or string:

1. The regex-based detection may match inside strings
2. Consider extracting the string to a constant
3. Or ignore the warning if the test is correctly classified

### Missing Violations

If violations are not detected:

1. Ensure the file has a recognizable test extension
2. Check the file naming matches patterns (e.g., `*_integration.rs`)
3. Verify the mock pattern is a known type

### Performance Issues

For very large codebases:

```bash
# Limit depth
swe-testspy scan --max-depth 5

# Scan specific directory
swe-testspy scan ./src/critical-module
```

## Library Usage

For programmatic access:

```rust
use swe_testspy::{Scanner, ScanConfig, OutputFormat, reporter};
use std::path::Path;

fn main() -> std::io::Result<()> {
    let config = ScanConfig {
        respect_gitignore: true,
        include_hidden: false,
        max_depth: Some(10),
    };

    let scanner = Scanner::with_config(config);
    let result = scanner.scan(Path::new("."));

    if result.has_violations() {
        reporter::report(&result, OutputFormat::Json)?;
        std::process::exit(1);
    }

    println!("No violations found in {} files", result.file_counts.total());
    Ok(())
}
```
