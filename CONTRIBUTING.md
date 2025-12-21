# Contributing to Rustratify

Thank you for your interest in contributing to Rustratify! This document provides guidelines to help you contribute effectively.

## Development Setup

### Prerequisites
- Rust 1.70 or later (MSRV)
- Familiarity with the SEA (Stratified Encapsulation Architecture) pattern

### Getting Started

1. **Clone the repository**
   ```bash
   git clone https://github.com/phdsystems/rustratify.git
   cd rustratify
   ```

2. **Run tests**
   ```bash
   cargo test
   ```

3. **Build documentation**
   ```bash
   cargo doc --open
   ```

4. **Run examples**
   ```bash
   cargo run --example sea_module
   ```

## Code Style

### Before Committing

1. **Format your code**
   ```bash
   cargo fmt
   ```

2. **Run clippy and fix warnings**
   ```bash
   cargo clippy --all-targets -- -D warnings
   ```

3. **Ensure all tests pass**
   ```bash
   cargo test --all-features
   ```

### Code Quality Standards

- Add tests for new features
- Update documentation for public APIs
- Follow existing code patterns
- Add examples for significant features
- Keep PRs focused and atomic

## Pull Request Process

1. **Fork the repository** and create a feature branch from `main`

2. **Make your changes**
   - Write clear, descriptive commit messages
   - Keep commits atomic and logical
   - Add tests for new functionality

3. **Update documentation**
   - Update README.md if adding user-facing features
   - Add inline documentation for public APIs
   - Update CHANGELOG.md under `[Unreleased]`

4. **Test thoroughly**
   - All existing tests must pass
   - New code should have tests
   - Run `cargo test --all-features`

5. **Submit Pull Request**
   - Provide a clear description of changes
   - Reference any related issues
   - Ensure CI checks pass

## Architectural Guidelines

Rustratify follows the **Stratified Encapsulation Architecture (SEA)** pattern:

- **L1 Common**: Types, errors, DTOs (no dependencies except external crates)
- **L2 SPI**: Provider traits (depends on L1)
- **L3 API**: Consumer contracts (depends on L1, L2)
- **L4 Core**: Implementations (depends on L1, L2, L3)
- **L5 Facade**: Public API (depends on L4, re-exports all)

When adding new features:
- Place types in the appropriate layer
- Maintain dependency rules (lower layers never depend on higher layers)
- Keep the facade layer clean and minimal

## Testing Guidelines

- **Unit tests**: In the same file as the code being tested
- **Integration tests**: In `tests/` directory
- **Examples**: In `examples/` directory for demonstrating features

## Documentation

- All public items must have doc comments
- Include examples in doc comments where helpful
- Keep examples simple and focused
- Use `///` for item-level docs, `//!` for module-level

## Release Process

(For maintainers)

1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md`
3. Create a git tag: `git tag v0.x.0`
4. Push tag: `git push origin v0.x.0`
5. Publish to crates.io: `cargo publish`

## Questions or Help?

- Open an issue for bugs or feature requests
- Start a discussion for questions about architecture or design

Thank you for contributing to Rustratify! 🚀
