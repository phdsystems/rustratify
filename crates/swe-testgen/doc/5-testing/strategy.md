# swe-testgen Testing Strategy

Extends [Base Testing Strategy](../../../../doc/5-testing/testing-strategy.md).

## Module-Specific Notes

- **Integration tests** use real tree-sitter parsers
- **E2E tests** use fixture source files (sample.ts, sample.py, etc.)
- Language features are feature-gated (`--features typescript,python`)

See [testing.md](testing.md) for test module details.
