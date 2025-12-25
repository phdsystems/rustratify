# Contributing to swe-fql

See the root [CONTRIBUTING.md](../../CONTRIBUTING.md) for general guidelines.

## Module-Specific Guidelines

### Adding a New Operator

1. Add token type to `fql-common/src/token.rs`
2. Add AST node to `fql-common/src/ast.rs`
3. Update lexer in `fql-core/src/lexer.rs`
4. Update parser in `fql-core/src/parser.rs`
5. Update executor in `fql-core/src/executor.rs`
6. Add tests
