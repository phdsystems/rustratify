# swe-vcs Overview

> **TLDR:** swe-vcs is a modular version control system abstraction following the SEA (Structurally-Extensible Architecture) framework, providing async and sync APIs for Git operations through a clean 5-layer architecture with support for multiple VCS providers.

## Table of Contents
- [What is swe-vcs?](#what-is-swe-vcs)
- [How Does It Work?](#how-does-it-work)
- [Why Use swe-vcs?](#why-use-swe-vcs)
- [Quick Start](#quick-start)
- [Architecture](#architecture)
- [Features](#features)

## What is swe-vcs?

swe-vcs is a version control system abstraction layer designed for the SWE Studio project. It provides:

- **Unified VCS API**: Consistent interface for version control operations regardless of the underlying VCS
- **Async & Sync Support**: Both async (service layer) and sync (provider layer) APIs for flexibility
- **Git Integration**: Production-ready Git support through libgit2 (git2-rs)
- **Extensible Design**: Easy to add support for additional VCS systems (Mercurial, SVN, etc.)
- **Type Safety**: Strong typing with Rust's type system ensures correctness
- **SEA Architecture**: Clean separation of concerns across 5 distinct layers

## How Does It Work?

swe-vcs operates on a 5-layer architecture:

```
┌─────────────────────────────────────────┐
│         vcs (L5: Facade)                │  ← Users import this
│  Re-exports all public APIs             │
└─────────────────────────────────────────┘
                    │
┌─────────────────────────────────────────┐
│      vcs-core (L4: Core)                │
│  - Git2Provider (Git implementation)    │  ← Core implementations
│  - DefaultVcsService (async wrapper)    │
└─────────────────────────────────────────┘
                    │
        ┌───────────┴───────────┐
        ▼                       ▼
┌──────────────────┐  ┌──────────────────┐
│  vcs-api (L3)    │  │  vcs-spi (L2)    │
│  - VcsService    │  │  - VcsProvider   │  ← Trait definitions
│    (async)       │  │    (sync)        │
└──────────────────┘  └──────────────────┘
        │                       │
        └───────────┬───────────┘
                    ▼
┌─────────────────────────────────────────┐
│    vcs-common (L1: Common)              │
│  - Types: VcsStatus, Commit, etc.       │  ← Shared data types
│  - Errors: VcsError                     │
└─────────────────────────────────────────┘
```

**Data Flow:**

1. **User Code** calls async methods on `VcsService`
2. **Service Layer** (vcs-core) wraps calls in async tasks
3. **Provider Layer** (vcs-core) executes sync Git operations via libgit2
4. **Results** flow back up through the layers as typed data structures

## Why Use swe-vcs?

### Clean Abstraction
- **Provider Independence**: Switch VCS backends without changing client code
- **Clear Contracts**: Well-defined traits separate API from implementation
- **Single Import**: Use the facade crate for all functionality

### Async Ready
- **Non-Blocking**: Async service layer integrates with tokio
- **Future-Proof**: Ready for async VCS operations and remote repositories
- **Flexible**: Sync provider layer for maximum performance

### Testable
- **Trait-Based**: Easy to mock providers and services
- **Comprehensive Tests**: 34 integration tests covering all operations
- **Real Git**: Tests use actual git repositories via tempdir

### Production Ready
- **Battle-Tested**: Built on git2-rs (libgit2 bindings)
- **Error Handling**: Rich error types with context
- **Type Safety**: Compile-time guarantees for correctness

## Quick Start

### Add Dependency

```toml
[dependencies]
swe-vcs = { path = "../swe-vcs/vcs" }
tokio = { version = "1.0", features = ["full"] }
```

### Basic Usage (Sync)

```rust
use swe_vcs::{Git2Provider, VcsProvider, FileStatus};

fn main() {
    // Create and open a repository
    let mut provider = Git2Provider::new();
    provider.open("/path/to/repo").expect("Failed to open repo");

    // Get repository status
    let status = provider.status().expect("Failed to get status");
    println!("Branch: {}", status.branch);

    for file in status.files {
        println!("{}: {:?}", file.path, file.status);
    }

    // Stage files
    provider.stage(&["README.md".to_string()]).expect("Failed to stage");

    // Create a commit
    let commit = provider.commit("Update README").expect("Failed to commit");
    println!("Created commit: {}", commit.id);
}
```

### Async Usage (Recommended)

```rust
use swe_vcs::{Git2Provider, DefaultVcsService, VcsService};

#[tokio::main]
async fn main() {
    // Create service with Git provider
    let provider = Git2Provider::new();
    let mut service = DefaultVcsService::new(provider);

    // Open repository
    service.open("/path/to/repo").await.expect("Failed to open");

    // Get status (non-blocking)
    let status = service.status().await.expect("Failed to get status");
    println!("Branch: {}", status.branch);

    // Stage and commit
    service.stage(&["src/main.rs".to_string()]).await.expect("Failed to stage");
    let commit = service.commit("Fix bug").await.expect("Failed to commit");

    // Get log
    let commits = service.log(10).await.expect("Failed to get log");
    for commit in commits {
        println!("{}: {}", &commit.id[..7], commit.message);
    }
}
```

## Architecture

swe-vcs follows the SEA (Structurally-Extensible Architecture) framework with 5 layers:

### L1: Common (vcs-common)
Shared types and error definitions used across all layers.

**Types:**
- `VcsStatus`: Repository status with branch and file changes
- `FileStatusEntry`: Individual file status (modified, added, deleted, etc.)
- `Commit`: Commit information (id, message, author, timestamp)
- `FileDiff`: File diff with hunks (stub)

**Errors:**
- `VcsError`: Comprehensive error types for all VCS operations

### L2: SPI (vcs-spi)
Service Provider Interface - trait for VCS implementations.

**Trait: `VcsProvider`**
- `open()`: Open a repository
- `status()`: Get repository status
- `stage()`, `unstage()`: Staging operations
- `commit()`: Create commits
- `log()`: Get commit history
- `diff()`: Get file diffs

### L3: API (vcs-api)
Consumer-facing async API trait.

**Trait: `VcsService`**
- Async versions of all `VcsProvider` methods
- Designed for integration with async ecosystems
- Non-blocking operations

### L4: Core (vcs-core)
Concrete implementations of both traits.

**Components:**
- `Git2Provider`: Implements `VcsProvider` using libgit2
- `DefaultVcsService`: Implements `VcsService` wrapping any `VcsProvider`

### L5: Facade (vcs)
Re-exports all public APIs for easy consumption.

See [architecture.md](3-design/architecture.md) for detailed design documentation.

## Features

### Implemented
- ✅ Repository opening and validation
- ✅ Status checking (branch, files, staged/unstaged)
- ✅ File staging
- ✅ Commit creation with author info
- ✅ Commit log retrieval
- ✅ Error handling for all operations
- ✅ Async service layer
- ✅ Comprehensive integration tests

### Planned
- ⏳ Unstage implementation (currently stub)
- ⏳ Diff implementation (currently stub)
- ⏳ Branch operations (create, switch, merge)
- ⏳ Remote operations (push, pull, fetch)
- ⏳ Tag operations
- ⏳ Stash operations
- ⏳ Alternative VCS providers (Mercurial, SVN)

## Testing

swe-vcs has comprehensive test coverage:

- **34 Integration Tests**: Testing real Git operations
- **Git Provider Tests**: 23 tests covering all Git2Provider functionality
- **Service Tests**: 11 tests covering async DefaultVcsService
- **Real Repositories**: Uses tempdir and git2::Repository::init for realistic testing
- **Error Cases**: Tests error handling for invalid operations

Run tests:
```bash
cd crates/swe-vcs
cargo test -p vcs-core
```

See [testing.md](5-testing/testing.md) for detailed testing documentation.

## Documentation

- **[Overview](overview.md)** - This document
- **[Architecture](3-design/architecture.md)** - Detailed architectural design
- **[Testing](5-testing/testing.md)** - Testing strategy and test documentation

## License

Part of the SWE Studio project.
