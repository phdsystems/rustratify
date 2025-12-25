# swe-testspy CLI Reference

## Commands

### scan

Scan directory for mock violations in test files.

```bash
swe-testspy scan [PATH] [OPTIONS]
```

#### Arguments
- `PATH` - Directory to scan (default: current directory)

#### Options
| Flag | Description |
|------|-------------|
| `-o, --output <FORMAT>` | Output format: `terminal`, `json`, `github` (default: terminal) |
| `-s, --strict` | Exit with non-zero code if violations found |
| `--hidden` | Include hidden files in scan |
| `--no-gitignore` | Ignore .gitignore files |
| `--max-depth <N>` | Maximum directory depth to traverse |

#### Examples

```bash
# Basic scan
swe-testspy scan

# Scan with JSON output
swe-testspy scan --output json

# CI mode (fail on violations)
swe-testspy scan --strict --output github

# Scan specific directory
swe-testspy scan ./my-project --max-depth 5
```

### list

List test files by type.

```bash
swe-testspy list [PATH] [OPTIONS]
```

#### Arguments
- `PATH` - Directory to scan (default: current directory)

#### Options
| Flag | Description |
|------|-------------|
| `-t, --test-type <TYPE>` | Filter by type: `unit`, `integration`, `e2e`, `contract`, `unknown` |
| `--hidden` | Include hidden files |
| `--no-gitignore` | Ignore .gitignore files |

#### Examples

```bash
# List all test files
swe-testspy list

# List only integration tests
swe-testspy list --test-type integration

# List tests in specific directory
swe-testspy list ./src --test-type unit
```

### stats

Show test file statistics.

```bash
swe-testspy stats [PATH]
```

#### Arguments
- `PATH` - Directory to scan (default: current directory)

#### Examples

```bash
swe-testspy stats
# Output:
# Test File Statistics
# ====================
#   Unit tests:        42
#   Integration tests: 15
#   E2E tests:         3
#   Contract tests:    0
#   Unknown:           7
#   ─────────────────────
#   Total:             67
```

## Exit Codes

| Code | Description |
|------|-------------|
| 0 | Success (no violations, or violations found without --strict) |
| 1 | Failure (violations found with --strict, or error) |

## Output Formats

### Terminal
Human-readable output with colors and code snippets:
```
VIOLATION: Mock in integration test
  File: tests/api_integration.rs:7:1
  Pattern: mockall import

    7 | use mockall::{mock, predicate::*};
       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

### JSON
Machine-readable format for programmatic use:
```json
{
  "root": "./",
  "violations": [
    {
      "file": "tests/api_integration.rs",
      "line": 7,
      "column": 1,
      "test_type": "integration",
      "pattern": "import",
      "message": "mock library import in integration test",
      "snippet": "use mockall::{mock, predicate::*};"
    }
  ],
  "summary": {
    "files_scanned": 42,
    "violations_found": 1,
    "has_violations": true
  }
}
```

### GitHub
GitHub Actions annotation format:
```
::error file=tests/api_integration.rs,line=7::Mock in integration test: mockall import
```
