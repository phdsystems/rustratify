# Toolchain

This document describes the development toolchain and dependencies for swe-testgen.

## Rust Version

- **Minimum Supported Rust Version (MSRV):** 1.70.0
- **Edition:** 2021

## Core Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `tokio` | 1.0 | Async runtime (sync features) |
| `async-trait` | 0.1 | Async trait support |
| `serde` | 1.0 | Serialization with derive |
| `serde_json` | 1.0 | JSON parsing |
| `thiserror` | 1.0 | Error handling |
| `tree-sitter` | 0.20 | Parsing framework (optional) |

## Layer Dependencies

### L1: swe-testgen-common
```toml
[dependencies]
serde = { version = "1.0", features = ["derive"] }
thiserror = "1.0"
```

### L2: swe-testgen-spi
```toml
[dependencies]
swe-testgen-common = { path = "../swe-testgen-common" }
async-trait = "0.1"
```

### L3: swe-testgen-api
```toml
[dependencies]
swe-testgen-common = { path = "../swe-testgen-common" }
async-trait = "0.1"
```

### L4: swe-testgen-core
```toml
[dependencies]
swe-testgen-common = { path = "../swe-testgen-common" }
swe-testgen-spi = { path = "../swe-testgen-spi" }
swe-testgen-api = { path = "../swe-testgen-api" }
async-trait = "0.1"
tokio = { version = "1.0", features = ["sync"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
thiserror = "1.0"

# Parser implementations (optional)
tree-sitter = { version = "0.20", optional = true }
tree-sitter-typescript = { version = "0.20", optional = true }
tree-sitter-python = { version = "0.20", optional = true }
tree-sitter-rust = { version = "0.20", optional = true }
tree-sitter-java = { version = "0.20", optional = true }
tree-sitter-go = { version = "0.20", optional = true }
```

### L5: swe-testgen (Facade)
```toml
[dependencies]
swe-testgen-common = { path = "../swe-testgen-common" }
swe-testgen-spi = { path = "../swe-testgen-spi" }
swe-testgen-api = { path = "../swe-testgen-api" }
swe-testgen-core = { path = "../swe-testgen-core" }
```

## Feature Flags

| Feature | Description | Dependencies |
|---------|-------------|--------------|
| `default` | TypeScript + Python | `typescript`, `python` |
| `typescript` | TypeScript parsing | `tree-sitter`, `tree-sitter-typescript` |
| `python` | Python parsing | `tree-sitter`, `tree-sitter-python` |
| `rust` | Rust parsing | `tree-sitter`, `tree-sitter-rust` |
| `java` | Java parsing | `tree-sitter`, `tree-sitter-java` |
| `go` | Go parsing | `tree-sitter`, `tree-sitter-go` |
| `all-languages` | All language support | All tree-sitter parsers |

## Build Commands

```bash
# Check compilation (default features)
cargo check -p swe-testgen-core

# Check with all languages
cargo check -p swe-testgen-core --features all-languages

# Run clippy
cargo clippy -p swe-testgen-core -- -D warnings

# Run tests
cargo test -p swe-testgen-core

# Build with specific language
cargo build -p swe-testgen-core --features rust

# Build documentation
cargo doc -p swe-testgen-core --no-deps

# Build release with all languages
cargo build -p swe-testgen --release --features all-languages
```

## Dev Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `tempfile` | 3.0 | Temporary directories for tests |

## Platform Support

| Platform | Status | Notes |
|----------|--------|-------|
| Linux | ✅ Full | Primary development platform |
| macOS | ✅ Full | Tested |
| Windows | ✅ Full | tree-sitter compiles natively |

## Tree-Sitter Requirements

Tree-sitter grammars require a C compiler:

| Platform | Compiler |
|----------|----------|
| Linux | `gcc` or `clang` |
| macOS | Xcode Command Line Tools |
| Windows | MSVC or MinGW |

## Dependency Graph

```
swe-testgen (L5 Facade)
    ├── swe-testgen-core (L4)
    │   ├── swe-testgen-api (L3)
    │   │   └── swe-testgen-common (L1)
    │   ├── swe-testgen-spi (L2)
    │   │   └── swe-testgen-common (L1)
    │   ├── swe-testgen-common (L1)
    │   ├── tokio
    │   ├── serde / serde_json
    │   └── tree-sitter (optional)
    │       ├── tree-sitter-typescript
    │       ├── tree-sitter-python
    │       ├── tree-sitter-rust
    │       ├── tree-sitter-java
    │       └── tree-sitter-go
    ├── swe-testgen-api (L3)
    ├── swe-testgen-spi (L2)
    └── swe-testgen-common (L1)
```

## Language Support Matrix

| Language | Feature Flag | Parser | Status |
|----------|--------------|--------|--------|
| TypeScript | `typescript` | tree-sitter-typescript | ✅ |
| Python | `python` | tree-sitter-python | ✅ |
| Rust | `rust` | tree-sitter-rust | ✅ |
| Java | `java` | tree-sitter-java | ✅ |
| Go | `go` | tree-sitter-go | ✅ |

## Version Pinning

Critical dependencies are pinned:

- `tree-sitter = "0.20"` - Parser API stability
- `tokio = "1.0"` - Async runtime compatibility
- Language parsers match tree-sitter version
