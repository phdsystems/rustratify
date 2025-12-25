# swe-testspy Requirements

## Problem Statement

The project has documented testing rules that prohibit mock usage in integration and contract tests, but there is no automated enforcement. Developers can violate these rules without any warning or CI failure.

## Goals

1. **Enforce Testing Rules**: Automatically detect when mocking frameworks are used in test types where they are prohibited
2. **CI Integration**: Provide output formats suitable for GitHub Actions and other CI systems
3. **Developer Experience**: Give clear, actionable feedback with file:line references

## Functional Requirements

### FR-1: Test File Classification
- Classify test files by naming convention and location
- Support patterns: `*_unit.rs`, `*_integration.rs`, `*_e2e.rs`, `*_contract.rs`
- Support directory-based classification: `tests/integration/`, `tests/e2e/`

### FR-2: Mock Pattern Detection
- Detect Rust mockall patterns:
  - `use mockall::*` imports
  - `mock! {}` macro invocations
  - `MockService::new()` instantiations
  - `.expect_*()` method calls
- Detect TypeScript/JavaScript mock patterns:
  - `import { mock } from 'bun:test'`
  - `mock.module()`, `jest.mock()`, `vi.mock()`

### FR-3: File Scanning
- Walk directory trees respecting `.gitignore`
- Support configurable depth limits
- Filter by language (Rust, TypeScript, JavaScript)

### FR-4: Reporting
- Terminal output with colors and code snippets
- JSON output for programmatic consumption
- GitHub Actions annotation format

### FR-5: CLI Interface
- `scan` command for violation detection
- `list` command for test file enumeration
- `stats` command for file count statistics
- `--strict` flag for CI failure mode

## Non-Functional Requirements

### NFR-1: Performance
- Scan large codebases (1000+ files) in under 5 seconds

### NFR-2: Accuracy
- Zero false positives on standard mock patterns
- Detection within code, not comments or strings (best effort)

### NFR-3: Maintainability
- Modular architecture for adding new patterns
- Comprehensive unit tests for each module

## Out of Scope

- AST-based detection (using tree-sitter)
- Auto-fixing violations
- IDE integrations
