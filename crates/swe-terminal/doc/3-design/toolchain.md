# Toolchain

This document describes the development toolchain and dependencies for swe-terminal.

## Rust Version

- **Minimum Supported Rust Version (MSRV):** 1.70.0
- **Edition:** 2021

## Core Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `rustratify` | local | SEA framework (Registry, Provider, EventStream) |
| `tokio` | 1.0 | Async runtime with full features |
| `async-trait` | 0.1 | Async trait support |
| `futures` | 0.3 | Future combinators and streams |
| `portable-pty` | 0.8 | Cross-platform PTY abstraction |
| `tracing` | 0.1 | Structured logging |

## Layer Dependencies

### L1: terminal-common
```toml
[dependencies]
serde = { version = "1.0", features = ["derive"] }
thiserror = "1.0"
```

### L2: terminal-spi
```toml
[dependencies]
terminal-common = { path = "../terminal-common" }
async-trait = "0.1"
futures-core = "0.3"
```

### L3: terminal-api
```toml
[dependencies]
terminal-common = { path = "../terminal-common" }
terminal-spi = { path = "../terminal-spi" }
async-trait = "0.1"
rustratify = { path = "..." }
```

### L4: terminal-core
```toml
[dependencies]
terminal-common = { path = "../terminal-common" }
terminal-spi = { path = "../terminal-spi" }
terminal-api = { path = "../terminal-api" }
rustratify = { path = "..." }
async-trait = "0.1"
tokio = { version = "1.0", features = ["full"] }
tokio-stream = "0.1"
futures = "0.3"
portable-pty = "0.8"
tracing = "0.1"

[target.'cfg(unix)'.dependencies]
libc = "0.2"
```

### L5: terminal (Facade)
```toml
[dependencies]
terminal-common = { path = "../terminal-common" }
terminal-spi = { path = "../terminal-spi" }
terminal-api = { path = "../terminal-api" }
terminal-core = { path = "../terminal-core" }
```

## Dev Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `tokio` | 1.0 | Test runtime with test-util feature |
| `tempfile` | 3.0 | Temporary directories for tests |
| `which` | 6.0 | Finding shell binaries |

## Optional Features

### Console Feature (tokio-console)

For runtime async diagnostics:

```toml
[dependencies]
console-subscriber = { version = "0.4", optional = true }

[features]
console = ["console-subscriber"]
```

**Usage:**
```bash
RUSTFLAGS="--cfg tokio_unstable" cargo run --features console
```

## Build Commands

```bash
# Check compilation
cargo check -p terminal-core --all-targets

# Run clippy
cargo clippy -p terminal-core -- -D warnings

# Run tests
cargo test -p terminal-core

# Build documentation
cargo doc -p terminal-core --no-deps

# Build release
cargo build -p swe-terminal --release
```

## Platform Support

| Platform | Status | Notes |
|----------|--------|-------|
| Linux | ✅ Full | Primary development platform |
| macOS | ✅ Full | Tested |
| Windows | ⚠️ Partial | PTY support via ConPTY |

## External Tools

| Tool | Purpose | Installation |
|------|---------|--------------|
| `nu` (Nushell) | Default shell | `cargo install nu` or system package |
| `tokio-console` | Async debugging | `cargo install tokio-console` |

## Dependency Graph

```
swe-terminal (L5 Facade)
    ├── terminal-core (L4)
    │   ├── terminal-api (L3)
    │   │   ├── terminal-spi (L2)
    │   │   │   └── terminal-common (L1)
    │   │   └── terminal-common (L1)
    │   ├── terminal-spi (L2)
    │   ├── terminal-common (L1)
    │   ├── rustratify
    │   ├── tokio
    │   ├── portable-pty
    │   └── futures
    ├── terminal-api (L3)
    ├── terminal-spi (L2)
    └── terminal-common (L1)
```

## Version Pinning

Critical dependencies are pinned to avoid breaking changes:

- `portable-pty = "0.8"` - PTY API stability
- `tokio = "1.0"` - Async runtime compatibility
- `rustratify` - Local path, version controlled with project
