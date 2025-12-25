# GQL Development Setup Guide

> **TLDR:** Clone → Install Rust → cargo build → cargo test

## Prerequisites

| Requirement | Version | Check Command |
|-------------|---------|---------------|
| Rust | 1.75+ | `rustc --version` |
| Cargo | 1.75+ | `cargo --version` |
| Git | 2.30+ | `git --version` |

## Quick Start

```bash
# Clone repository (if not already)
git clone https://github.com/phdsystems/swe-studio.git
cd swe-studio

# Navigate to GQL crate
cd crates/swe-gql

# Build
cargo build

# Test
cargo test

# Run a quick example
cargo run --example simple_query
```

## Platform-Specific Setup

### Windows

1. Install Rust via rustup:
   ```powershell
   winget install Rustlang.Rust.GNU
   # or
   Invoke-WebRequest -Uri https://win.rustup.rs -OutFile rustup-init.exe
   .\rustup-init.exe
   ```

2. Install Visual Studio Build Tools (for git2 native deps):
   ```powershell
   winget install Microsoft.VisualStudio.2022.BuildTools
   ```

3. Verify:
   ```powershell
   rustc --version
   cargo --version
   ```

### Linux (Ubuntu/Debian)

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# Install build dependencies
sudo apt update
sudo apt install build-essential pkg-config libssl-dev libgit2-dev

# Verify
rustc --version
cargo --version
```

### macOS

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# Install dependencies via Homebrew
brew install libgit2 openssl pkg-config

# Verify
rustc --version
cargo --version
```

## IDE Setup

### VS Code

1. Install extensions:
   - rust-analyzer
   - Even Better TOML
   - crates

2. Settings (`.vscode/settings.json`):
   ```json
   {
     "rust-analyzer.cargo.features": "all",
     "rust-analyzer.checkOnSave.command": "clippy",
     "rust-analyzer.inlayHints.parameterHints.enable": true
   }
   ```

### IntelliJ/RustRover

1. Install Rust plugin
2. Configure: File → Settings → Languages & Frameworks → Rust
3. Enable: Use clippy for lints

## Project Structure

```
crates/swe-gql/
├── Cargo.toml           # Workspace manifest
├── gql-common/          # L1: Shared types
│   └── src/
│       ├── lib.rs
│       ├── token.rs
│       ├── ast.rs
│       ├── types.rs
│       ├── error.rs
│       └── result.rs
├── gql-spi/             # L2: Provider traits
│   └── src/
│       ├── lib.rs
│       ├── backend.rs
│       ├── cli.rs
│       └── filter.rs
├── gql-api/             # L3: Consumer API
│   └── src/
│       ├── lib.rs
│       ├── engine.rs
│       └── stream.rs
├── gql-core/            # L4: Implementation
│   └── src/
│       ├── lib.rs
│       ├── lexer.rs
│       ├── parser.rs
│       ├── optimizer.rs
│       ├── executor.rs
│       └── backends/
│           ├── mod.rs
│           ├── git2_backend.rs
│           └── cli_backend.rs
├── swe-gql/             # L5: Facade
│   └── src/lib.rs
└── doc/                 # Documentation
    ├── overview.md
    ├── 3-design/
    ├── 4-development/
    └── 6-deployment/
```

## Common Commands

```bash
# Build
cargo build                 # Debug build
cargo build --release       # Release build

# Test
cargo test                  # All tests
cargo test -p gql-core      # Specific crate
cargo test test_lexer       # Specific test

# Lint
cargo fmt                   # Format code
cargo clippy                # Run linter

# Documentation
cargo doc --open            # Generate and view docs
```

## Troubleshooting

### git2 linking errors

```bash
# Linux
sudo apt install libgit2-dev

# macOS
brew install libgit2
export PKG_CONFIG_PATH="/opt/homebrew/opt/libgit2/lib/pkgconfig"

# Windows - use vendored version
# In Cargo.toml:
# git2 = { version = "0.19", features = ["vendored-libgit2"] }
```

### OpenSSL errors

```bash
# Linux
sudo apt install libssl-dev

# macOS
brew install openssl
export OPENSSL_DIR=$(brew --prefix openssl)
```

### Slow builds

```bash
# Use sccache
cargo install sccache
export RUSTC_WRAPPER=sccache

# Use mold linker (Linux)
sudo apt install mold
# In .cargo/config.toml:
# [target.x86_64-unknown-linux-gnu]
# linker = "clang"
# rustflags = ["-C", "link-arg=-fuse-ld=mold"]
```

## Next Steps

1. Read [Developer Guide](developer-guide.md) for contribution guidelines
2. Explore [Architecture](../3-design/architecture.md) for system design
3. Run tests: `cargo test`
4. Try examples: `cargo run --example simple_query`
