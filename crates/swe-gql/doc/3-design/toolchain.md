# GQL Toolchain

> **TLDR:** Rust + git2 + tokio. Build with cargo, test with cargo test.

## Build Requirements

| Tool | Version | Purpose |
|------|---------|---------|
| Rust | 1.75+ | Compiler |
| Cargo | 1.75+ | Build system |
| Git | 2.30+ | Required for CLI backend |
| libgit2 | 1.7+ | Native git operations |

## Dependencies

### Workspace Dependencies

```toml
[workspace.dependencies]
# Git operations
git2 = "0.19"

# Async runtime
tokio = { version = "1", features = ["full"] }
async-trait = "0.1"
tokio-stream = "0.1"

# Serialization
serde = { version = "1", features = ["derive"] }
serde_json = "1"

# Date/time
chrono = { version = "0.4", features = ["serde"] }

# Error handling
thiserror = "1"

# Testing
tempfile = "3"
```

### Layer Dependencies

```
swe-gql
├── gql-common (no external deps, just serde/chrono/thiserror)
├── gql-spi → gql-common + async-trait
├── gql-api → gql-common + async-trait + tokio-stream
├── gql-core → all above + git2 + tokio
└── swe-gql → all above (facade re-exports)
```

## Build Commands

```bash
# Build all crates
cargo build

# Build specific crate
cargo build -p gql-core

# Build release
cargo build --release

# Check without building
cargo check
```

## Test Commands

```bash
# Run all tests
cargo test

# Run specific crate tests
cargo test -p gql-core

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_simple_select
```

## Lint Commands

```bash
# Format code
cargo fmt

# Check formatting
cargo fmt -- --check

# Run clippy
cargo clippy

# Run clippy with all warnings as errors
cargo clippy -- -D warnings
```

## Documentation

```bash
# Generate docs
cargo doc

# Generate and open docs
cargo doc --open

# Generate docs for all dependencies
cargo doc --document-private-items
```

## Benchmarks

```bash
# Run benchmarks (requires nightly or criterion)
cargo bench

# Profile with flamegraph
cargo flamegraph --bin gql-bench
```

## CI Pipeline

```yaml
# .github/workflows/ci.yml
jobs:
  build:
    steps:
      - cargo fmt -- --check
      - cargo clippy -- -D warnings
      - cargo test
      - cargo doc
```

## IDE Setup

### VS Code

```json
// settings.json
{
  "rust-analyzer.cargo.features": "all",
  "rust-analyzer.checkOnSave.command": "clippy"
}
```

### IntelliJ/RustRover

- Install Rust plugin
- Enable clippy on save
- Set cargo features to "all"

## Debugging

```bash
# Debug build with symbols
cargo build

# Run with RUST_BACKTRACE
RUST_BACKTRACE=1 cargo test

# Run with RUST_LOG
RUST_LOG=gql_core=debug cargo run
```

## Platform Notes

### Windows

- Requires Visual Studio Build Tools
- git2 may need OpenSSL (use vendored feature)
- Use `pwsh` or `cmd` for shell commands

### Linux/macOS

- Requires libgit2-dev (Ubuntu) or libgit2 (brew)
- May need pkg-config for git2 linking
