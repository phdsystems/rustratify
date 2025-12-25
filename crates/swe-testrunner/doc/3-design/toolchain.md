# Toolchain

This document describes the development toolchain and dependencies for swe-testrunner.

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
| `walkdir` | 2.0 | Recursive directory traversal |
| `serde_json` | 1.0 | JSON parsing for package.json |
| `tracing` | 0.1 | Structured logging |

## Layer Dependencies

### L1: testrunner-common
```toml
[dependencies]
serde = { version = "1.0", features = ["derive"] }
thiserror = "1.0"
```

### L2: testrunner-spi
```toml
[dependencies]
testrunner-common = { path = "../testrunner-common" }
async-trait = "0.1"
rustratify = { path = "..." }
```

### L3: testrunner-api
```toml
[dependencies]
testrunner-common = { path = "../testrunner-common" }
async-trait = "0.1"
rustratify = { path = "..." }
```

### L4: testrunner-core
```toml
[dependencies]
testrunner-common = { path = "../testrunner-common" }
testrunner-spi = { path = "../testrunner-spi" }
testrunner-api = { path = "../testrunner-api" }
rustratify = { path = "..." }
async-trait = "0.1"
tokio = { version = "1.0", features = ["full"] }
tokio-stream = "0.1"
futures = "0.3"
serde_json = "1.0"
tracing = "0.1"
walkdir = "2.0"
```

### L5: swe-testrunner (Facade)
```toml
[dependencies]
testrunner-common = { path = "../testrunner-common" }
testrunner-spi = { path = "../testrunner-spi" }
testrunner-api = { path = "../testrunner-api" }
testrunner-core = { path = "../testrunner-core" }
```

## Dev Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `tokio` | 1.0 | Test runtime with test-util feature |
| `tempfile` | 3.0 | Temporary directories for tests |

## Build Commands

```bash
# Check compilation
cargo check -p testrunner-core --all-targets

# Run clippy
cargo clippy -p testrunner-core -- -D warnings

# Run tests
cargo test -p testrunner-core

# Run integration tests
cargo test -p testrunner-core --test integration_tests

# Build documentation
cargo doc -p testrunner-core --no-deps

# Build release
cargo build -p swe-testrunner --release
```

## Platform Support

| Platform | Status | Notes |
|----------|--------|-------|
| Linux | ✅ Full | Primary development platform |
| macOS | ✅ Full | Tested |
| Windows | ✅ Full | Process spawning works |

## External Tools

| Tool | Purpose | Installation |
|------|---------|--------------|
| `npx` | Running Playwright | Comes with Node.js |
| `playwright` | Test framework | `npm install @playwright/test` |

## Dependency Graph

```
swe-testrunner (L5 Facade)
    ├── testrunner-core (L4)
    │   ├── testrunner-api (L3)
    │   │   └── testrunner-common (L1)
    │   ├── testrunner-spi (L2)
    │   │   └── testrunner-common (L1)
    │   ├── testrunner-common (L1)
    │   ├── rustratify
    │   ├── tokio
    │   ├── walkdir
    │   └── serde_json
    ├── testrunner-api (L3)
    ├── testrunner-spi (L2)
    └── testrunner-common (L1)
```

## Provider Dependencies

Each test framework provider may require external tools:

| Provider | External Dependency | Detection |
|----------|---------------------|-----------|
| PlaywrightProvider | `@playwright/test` in package.json | package.json + config file |
| CypressProvider (future) | `cypress` in package.json | package.json + config file |
| JestProvider (future) | `jest` in package.json | package.json + config file |

## Version Pinning

Critical dependencies are pinned to avoid breaking changes:

- `tokio = "1.0"` - Async runtime compatibility
- `walkdir = "2.0"` - Directory traversal API
- `rustratify` - Local path, version controlled with project
