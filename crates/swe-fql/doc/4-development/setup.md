# FQL Development Setup

This guide helps you set up your development environment for working on FQL.

## Prerequisites

### Required

- **Rust** (1.75.0 or later)
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```

- **Git**
  ```bash
  # Ubuntu/Debian
  sudo apt install git

  # macOS
  brew install git
  ```

### Optional but Recommended

- **ripgrep** (for content search provider)
  ```bash
  # Ubuntu/Debian
  sudo apt install ripgrep

  # macOS
  brew install ripgrep

  # Windows
  cargo install ripgrep
  ```

- **rust-analyzer** (for IDE support)
  ```bash
  rustup component add rust-analyzer
  ```

## Cloning the Repository

```bash
git clone https://github.com/your-org/swe-studio.git
cd swe-studio/crates/swe-fql
```

## Building the Project

### Build all crates
```bash
cargo build --workspace
```

### Build in release mode
```bash
cargo build --workspace --release
```

### Build a specific crate
```bash
cargo build -p fql-core
```

## Running Tests

### Run all tests
```bash
cargo test --workspace
```

### Run tests for a specific crate
```bash
cargo test -p fql-core
```

### Run tests with output
```bash
cargo test --workspace -- --nocapture
```

### Run specific test
```bash
cargo test test_parse_simple_query
```

## Code Quality Tools

### Linting with Clippy

```bash
# Check for lints
cargo clippy --workspace

# Check with warnings as errors
cargo clippy --workspace -- -D warnings
```

### Formatting with rustfmt

```bash
# Check formatting
cargo fmt --all -- --check

# Format code
cargo fmt --all
```

### Security Auditing

```bash
# Install cargo-audit
cargo install cargo-audit

# Run security audit
cargo audit
```

## Documentation

### Generate documentation
```bash
cargo doc --workspace --no-deps --open
```

### Check documentation links
```bash
cargo doc --workspace --no-deps
```

## Benchmarking

### Install criterion
```bash
# Already included in dev-dependencies
```

### Run benchmarks
```bash
cargo bench --workspace
```

### Run specific benchmark
```bash
cargo bench --bench query_parsing
```

## Code Coverage

### Install tarpaulin (Linux only)
```bash
cargo install cargo-tarpaulin
```

### Generate coverage report
```bash
cargo tarpaulin --workspace --out Html --output-dir coverage
```

### View coverage report
```bash
open coverage/index.html  # macOS
xdg-open coverage/index.html  # Linux
```

## IDE Setup

### Visual Studio Code

1. Install extensions:
   - rust-analyzer
   - CodeLLDB (for debugging)
   - crates (dependency management)

2. Create `.vscode/settings.json`:
```json
{
  "rust-analyzer.cargo.features": "all",
  "rust-analyzer.checkOnSave.command": "clippy",
  "rust-analyzer.inlayHints.enable": true
}
```

3. Create `.vscode/launch.json` for debugging:
```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "type": "lldb",
      "request": "launch",
      "name": "Debug unit tests",
      "cargo": {
        "args": ["test", "--no-run", "--lib", "--package=fql-core"],
        "filter": {
          "name": "fql-core",
          "kind": "lib"
        }
      },
      "args": [],
      "cwd": "${workspaceFolder}"
    }
  ]
}
```

### IntelliJ IDEA / CLion

1. Install the Rust plugin
2. Open the project
3. Wait for indexing to complete
4. Run configurations will be auto-detected

## Environment Variables

### Logging
```bash
# Enable debug logging
export RUST_LOG=debug

# Enable trace logging for specific module
export RUST_LOG=fql_core=trace

# Run with logging
RUST_LOG=debug cargo test
```

### Backtrace
```bash
# Enable full backtrace on panic
export RUST_BACKTRACE=1

# Enable full backtrace
export RUST_BACKTRACE=full
```

## Common Development Tasks

### Add a new dependency
```bash
# To fql-core
cargo add --package fql-core serde

# With features
cargo add --package fql-core serde --features derive
```

### Update dependencies
```bash
# Update all dependencies
cargo update

# Update specific dependency
cargo update ripgrep
```

### Check for outdated dependencies
```bash
# Install cargo-outdated
cargo install cargo-outdated

# Check outdated deps
cargo outdated --workspace
```

### Clean build artifacts
```bash
cargo clean
```

### Check compilation without building
```bash
cargo check --workspace
```

## Troubleshooting

### Build fails with "linker not found"

**Ubuntu/Debian:**
```bash
sudo apt install build-essential
```

**macOS:**
```bash
xcode-select --install
```

### Tests fail with "file not found"

Ensure you're running tests from the workspace root:
```bash
cd /path/to/swe-studio
cargo test -p fql-core
```

### rust-analyzer not working

1. Restart rust-analyzer
2. Check for updates: `rustup update`
3. Rebuild: `cargo clean && cargo build`

### Slow compilation

Enable incremental compilation and use more CPU cores:
```bash
# Add to ~/.cargo/config.toml
[build]
incremental = true
jobs = 8  # adjust to your CPU count
```

## CI/CD

The project uses GitHub Actions for CI. See `.github/workflows/rust.yml` for details.

### Running CI checks locally

```bash
# All checks
./scripts/ci-check.sh

# Or manually:
cargo fmt --all -- --check
cargo clippy --workspace -- -D warnings
cargo test --workspace
cargo doc --workspace --no-deps
```

## Next Steps

- Read the [Developer Guide](developer-guide.md)
- Review the [Testing Strategy](../5-testing/testing-strategy.md)
- Explore the [Architecture Documentation](../3-design/architecture.md)
