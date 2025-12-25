# testrunner-core Tests

See [Testing Documentation](../../doc/5-testing/testing.md) for details.

## Quick Reference

| Category | Command |
|----------|---------|
| Unit | `cargo test -p testrunner-core --lib` |
| Integration | `cargo test -p testrunner-core --test integration_tests` |
| E2E | `cargo test -p testrunner-core --test e2e_tests -- --ignored` |

## Testing Rules

1. **Unit tests** → Mocks
2. **Integration tests** → Real components (no mocks)
3. **E2E tests** → Fixtures + real systems

> No mocking internal components in integration tests. External boundaries (network, filesystem, DB) may use test doubles for CI stability.

See [Base Testing Strategy](../../../../doc/5-testing/testing-strategy.md).
