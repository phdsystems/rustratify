# swe-terminal Testing

> **TLDR:** Unit tests use mocks, integration tests use real components, E2E tests use Playwright + test harness. Requires Nushell for E2E.

Extends [Base Testing Strategy](../../../../doc/5-testing/testing-strategy.md).

## Table of Contents
- [Test Layers](#test-layers)
- [Test Organization](#test-organization)
- [Running Tests](#running-tests)
- [Requirements](#requirements)
- [Platform Notes](#platform-notes)

## Test Layers

```
Playwright Tests (E2E)
        │ HTTP
        ▼
Test Harness (Axum)
        │ Rust API
        ▼
TerminalService (terminal-core)
        │ SPI
        ▼
LocalPtyEnvironment
        │ PTY I/O
        ▼
Shell (Nushell)
```

## Test Organization

| Category | Location | Dependencies | Run Command |
|----------|----------|--------------|-------------|
| Unit | `src/*.rs` | Mocks | `cargo test -p terminal-core --lib` |
| Integration | `terminal-core/tests/` | Real components | `cargo test -p terminal-core` |
| E2E | `tests/playwright/` | Harness + Playwright | See below |

### Directory Structure

```
terminal-core/tests/
├── integration/
│   ├── registry_test.rs      # EnvironmentRegistry logic
│   └── error_test.rs         # Error handling
├── e2e/
│   ├── pty_e2e.rs            # LocalPtyEnvironment + real shell
│   └── service_e2e.rs        # DefaultTerminalService + real shell
└── *_tests.rs                # Entry points

tests/playwright/
├── test-harness/             # Axum HTTP server
└── *.spec.ts                 # Playwright test specs
```

## Running Tests

```bash
# Unit + Integration (Rust)
cargo test -p terminal-core

# E2E (Playwright)
# Terminal 1: Start harness
cd tests/playwright/test-harness && cargo run

# Terminal 2: Run tests
cd tests/playwright && npm test
```

## Requirements

### Nushell

E2E tests require Nushell. Tests skip gracefully if unavailable.

```bash
export NUSHELL_BUNDLED_PATH=/path/to/nu
# Or: cargo install nu
```

## Platform Notes

| Platform | Shell | Notes |
|----------|-------|-------|
| Linux | bash/zsh/sh | Full support |
| macOS | bash/zsh | Full support |
| Windows | ConPTY | Limited, requires Windows 10+ |
