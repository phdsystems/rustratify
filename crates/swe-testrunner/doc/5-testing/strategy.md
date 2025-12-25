# swe-testrunner Testing Strategy

Extends [Base Testing Strategy](../../../../doc/5-testing/testing-strategy.md).

## Module-Specific Notes

- **Integration tests** verify provider registry and executor logic without spawning processes
- **E2E tests** require Node.js + npm installed, actually run Playwright
- E2E tests marked `#[ignore]` - run with `--ignored` flag

See [testing.md](testing.md) for test module details.
