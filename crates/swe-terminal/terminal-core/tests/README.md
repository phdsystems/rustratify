# terminal-core Tests

See [Testing Documentation](../../doc/5-testing/testing.md) for details.

## Quick Reference

| Category | Command |
|----------|---------|
| Unit | `cargo test -p terminal-core --lib` |
| Integration | `cargo test -p terminal-core --test integration_tests` |
| E2E | `cargo test -p terminal-core --test e2e_tests` |

## Directory Structure

```
tests/
├── integration/              # No shell spawning
│   ├── mod.rs
│   ├── registry_test.rs      # EnvironmentRegistry logic
│   └── error_test.rs         # Error types, conversion
├── integration_tests.rs      # Integration entry point
│
├── e2e/                      # Real shell spawning
│   ├── mod.rs
│   ├── pty_e2e.rs            # LocalPtyEnvironment + real shell
│   └── service_e2e.rs        # DefaultTerminalService + real shell
└── e2e_tests.rs              # E2E entry point
```

## Testing Rules

1. **Unit tests** → Mocks
2. **Integration tests** → Real components (no shell spawning)
3. **E2E tests** → Fixtures + real systems (Nushell/bash)

> No mocking internal components in integration tests. External boundaries (network, filesystem, DB) may use test doubles for CI stability.

See [Base Testing Strategy](../../../../doc/5-testing/testing-strategy.md).
