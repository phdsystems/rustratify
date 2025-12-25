# swe-testgen-core Tests

See [Testing Documentation](../../doc/5-testing/testing.md) for details.

## Quick Reference

| Category | Command |
|----------|---------|
| Unit | `cargo test -p swe-testgen-core --lib` |
| Integration | `cargo test -p swe-testgen-core --test parser_integration` |
| E2E | `cargo test -p swe-testgen-core --test e2e_tests` |

## Testing Rules

1. **Unit tests** → Mocks
2. **Integration tests** → Real components (no mocks)
3. **E2E tests** → Fixtures + real systems

> No mocking internal components in integration tests. External boundaries (network, filesystem, DB) may use test doubles for CI stability.

See [Base Testing Strategy](../../../../doc/5-testing/testing-strategy.md).
