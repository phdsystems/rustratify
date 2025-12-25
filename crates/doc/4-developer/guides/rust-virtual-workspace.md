# Rust Virtual Workspaces (Pure Crate Aggregators)

This guide explains how to create pure aggregator crates in Rust, similar to Java's Maven aggregator pattern.

## Overview

In Cargo, you can create a `Cargo.toml` that only defines a `[workspace]` section without a `[package]` section. This is called a **virtual manifest** or **virtual workspace** - it purely aggregates member crates without being a crate itself.

## Maven vs Cargo Comparison

| Maven | Cargo |
|-------|-------|
| `<packaging>pom</packaging>` | Virtual workspace (no `[package]`) |
| `<modules>` | `[workspace] members = [...]` |
| `<dependencyManagement>` | `[workspace.dependencies]` |
| Parent POM inheritance | `dep.workspace = true` |

## Creating a Virtual Workspace

### Step 1: Create the Root Cargo.toml

Create a `Cargo.toml` at the workspace root with only a `[workspace]` section (no `[package]` section):

```toml
# Cargo.toml (virtual workspace - pure aggregator)
[workspace]
members = [
    "crate-a",
    "crate-b",
    "crate-c",
]
resolver = "2"
```

### Step 2: Define Shared Dependencies (Optional)

Use `[workspace.dependencies]` to define dependency versions once:

```toml
[workspace]
members = [
    "crate-a",
    "crate-b",
    "crate-c",
]
resolver = "2"

[workspace.dependencies]
serde = { version = "1.0", features = ["derive"] }
tokio = { version = "1", features = ["full"] }
anyhow = "1.0"
thiserror = "1.0"
tracing = "0.1"
```

### Step 3: Reference Workspace Dependencies in Members

In each member crate's `Cargo.toml`, reference the workspace dependencies:

```toml
# crate-a/Cargo.toml
[package]
name = "crate-a"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = { workspace = true }
tokio = { workspace = true }

# You can add additional features to workspace dependencies
anyhow = { workspace = true }
```

## Key Features

### Shared Build Artifacts

All workspace members share a single `target/` directory at the workspace root. This:
- Reduces disk space usage
- Speeds up builds by sharing compiled dependencies
- Ensures consistent dependency versions across crates

### Workspace-Wide Commands

Run commands across all workspace members:

```bash
# Build all workspace members
cargo build --workspace

# Test all workspace members
cargo test --workspace

# Check all workspace members
cargo check --workspace

# Run clippy on all workspace members
cargo clippy --workspace
```

### Selective Builds

Build specific members using `-p` or `--package`:

```bash
# Build only crate-a
cargo build -p crate-a

# Build multiple specific crates
cargo build -p crate-a -p crate-b
```

## Advanced Configuration

### Excluding Members

Temporarily exclude members from workspace-wide commands:

```toml
[workspace]
members = [
    "crate-a",
    "crate-b",
    "crate-c",
]
exclude = [
    "experimental-crate",
]
```

### Glob Patterns

Use glob patterns to include multiple crates:

```toml
[workspace]
members = [
    "core/*",
    "services/*",
    "tools/*",
]
```

### Workspace Metadata

Add shared metadata for all workspace members:

```toml
[workspace.package]
version = "0.1.0"
authors = ["Your Team <team@example.com>"]
edition = "2021"
license = "MIT"
repository = "https://github.com/your-org/your-repo"
```

Then inherit in member crates:

```toml
# crate-a/Cargo.toml
[package]
name = "crate-a"
version.workspace = true
authors.workspace = true
edition.workspace = true
license.workspace = true
repository.workspace = true
```

### Workspace Lints

Define shared lint configurations (Rust 1.74+):

```toml
[workspace.lints.rust]
unsafe_code = "forbid"
unused = "warn"

[workspace.lints.clippy]
all = "warn"
pedantic = "warn"
```

Reference in member crates:

```toml
# crate-a/Cargo.toml
[lints]
workspace = true
```

## Example Project Structure

```
my-workspace/
├── Cargo.toml              # Virtual manifest (no [package])
├── Cargo.lock              # Shared lock file
├── target/                 # Shared build directory
├── crate-a/
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs
├── crate-b/
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs
└── crate-c/
    ├── Cargo.toml
    └── src/
        └── main.rs
```

## Complete Example

### Root Cargo.toml

```toml
[workspace]
members = [
    "core",
    "api",
    "cli",
]
resolver = "2"

[workspace.package]
version = "0.1.0"
edition = "2021"
license = "MIT"

[workspace.dependencies]
# Serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# Async runtime
tokio = { version = "1", features = ["full"] }

# Error handling
anyhow = "1.0"
thiserror = "1.0"

# Logging
tracing = "0.1"
tracing-subscriber = "0.3"

# Internal crates
core = { path = "core" }
api = { path = "api" }

[workspace.lints.clippy]
all = "warn"
```

### Member Cargo.toml (core/Cargo.toml)

```toml
[package]
name = "core"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
serde = { workspace = true }
thiserror = { workspace = true }

[lints]
workspace = true
```

### Member Cargo.toml (cli/Cargo.toml)

```toml
[package]
name = "cli"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
core = { workspace = true }
api = { workspace = true }
tokio = { workspace = true }
anyhow = { workspace = true }
tracing = { workspace = true }
tracing-subscriber = { workspace = true }

[lints]
workspace = true
```

## Best Practices

1. **Always use `resolver = "2"`** - This is the default for Rust 2021 edition but should be explicitly set for clarity.

2. **Centralize dependency versions** - Define all shared dependencies in `[workspace.dependencies]` to ensure consistency.

3. **Use workspace inheritance** - Inherit common package metadata to reduce duplication.

4. **Share lint configurations** - Use `[workspace.lints]` to enforce consistent code quality.

5. **Keep the virtual manifest minimal** - The root `Cargo.toml` should only contain workspace configuration, not crate-specific settings.

## References

- [Cargo Workspaces - The Cargo Book](https://doc.rust-lang.org/cargo/reference/workspaces.html)
- [Workspace Dependencies - The Cargo Book](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#inheriting-a-dependency-from-a-workspace)
