# swe-vcs

Version Control System integration following the SEA (Service-Extension-API) architecture pattern.

## Architecture Overview

This crate is organized into 5 layers following the SEA pattern:

### Layer 1: vcs-common (Types & Errors)
- **Purpose**: Core types and error definitions
- **Dependencies**: `serde`, `thiserror`, `git2`
- **Exports**:
  - Types: `FileStatus`, `VcsStatus`, `FileStatusEntry`, `Commit`, `DiffHunk`, `FileDiff`
  - Errors: `VcsError` enum with proper error handling

### Layer 2: vcs-spi (Service Provider Interface)
- **Purpose**: Provider trait for VCS implementations
- **Dependencies**: `vcs-common`
- **Exports**:
  - `VcsProvider` trait - synchronous VCS operations

### Layer 3: vcs-api (Application Programming Interface)
- **Purpose**: Async service trait for client consumption
- **Dependencies**: `vcs-common`, `async-trait`
- **Exports**:
  - `VcsService` trait - asynchronous VCS operations

### Layer 4: vcs-core (Implementation)
- **Purpose**: Concrete implementations
- **Dependencies**: `vcs-common`, `vcs-spi`, `vcs-api`, `git2`, `tokio`, `async-trait`
- **Exports**:
  - `Git2Provider` - Git implementation using git2-rs
  - `DefaultVcsService` - Async service wrapping VcsProvider

### Layer 5: vcs (Facade)
- **Purpose**: Public API facade
- **Dependencies**: All layers
- **Exports**: All public types, traits, and implementations

## Usage

```rust
use swe_vcs::{create_service, VcsService};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create a VCS service with Git support
    let mut service = create_service();

    // Open a repository
    service.open("/path/to/repo").await?;

    // Get repository status
    let status = service.status().await?;
    println!("Branch: {}", status.branch);
    println!("Files changed: {}", status.files.len());

    // Stage files
    service.stage(&["src/main.rs".to_string()]).await?;

    // Create a commit
    let commit = service.commit("feat: add new feature").await?;
    println!("Created commit: {}", commit.id);

    // Get commit log
    let commits = service.log(10).await?;
    for commit in commits {
        println!("{} - {}", commit.id, commit.message);
    }

    Ok(())
}
```

## Architecture Benefits

1. **Separation of Concerns**: Each layer has a clear responsibility
2. **Testability**: Easy to mock providers and services for testing
3. **Extensibility**: New VCS providers can be added without changing the API
4. **Type Safety**: Strong typing with proper error handling
5. **Async/Sync Flexibility**: Sync providers wrapped in async service layer

## Migrated From

This crate was migrated from `crates/vcs/` to follow the SEA architecture pattern used throughout the swe-studio project. The original synchronous `VcsManager` has been split into:
- `Git2Provider` (sync VCS operations)
- `DefaultVcsService` (async wrapper)

## Future Enhancements

- [ ] Complete the `unstage()` implementation
- [ ] Complete the `diff()` implementation with proper hunks
- [ ] Add support for more VCS operations (branches, remotes, etc.)
- [ ] Add support for other VCS systems (Mercurial, SVN, etc.)
- [ ] Add tests for all implementations
