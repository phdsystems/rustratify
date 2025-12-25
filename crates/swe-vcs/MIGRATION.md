# Migration from crates/vcs to crates/swe-vcs

This document describes the migration of the VCS module from a monolithic structure to the SEA (Service-Extension-API) architecture.

## Original Structure

**Location**: `crates/vcs/src/lib.rs` (228 lines)

**Components**:
- Types: FileStatus, VcsStatus, FileStatusEntry, Commit, DiffHunk, FileDiff
- Implementation: VcsManager struct with direct git2 operations
- Error Handling: String-based errors

## New SEA Structure

**Location**: `crates/swe-vcs/` (474 lines total, organized into 5 layers)

### Layer 1: vcs-common (105 lines)
**Files**:
- `src/lib.rs` (5 lines) - Module exports
- `src/types.rs` (54 lines) - Core type definitions
- `src/error.rs` (46 lines) - Proper error types with thiserror

**Migrated**:
- All type definitions from original lib.rs
- Created proper VcsError enum replacing String errors

### Layer 2: vcs-spi (32 lines)
**Files**:
- `src/lib.rs` (4 lines) - Module exports
- `src/provider.rs` (28 lines) - VcsProvider trait

**Migrated**:
- Extracted VcsManager methods as trait interface
- Made it synchronous and provider-agnostic

### Layer 3: vcs-api (34 lines)
**Files**:
- `src/lib.rs` (4 lines) - Module exports
- `src/service.rs` (30 lines) - VcsService async trait

**Created**:
- Async API layer for client consumption
- Same interface as VcsProvider but with async methods

### Layer 4: vcs-core (256 lines)
**Files**:
- `src/lib.rs` (5 lines) - Module exports
- `src/git.rs` (187 lines) - Git2Provider implementation
- `src/service.rs` (64 lines) - DefaultVcsService implementation

**Migrated**:
- VcsManager logic → Git2Provider
- Created DefaultVcsService to wrap provider with async operations
- Improved error handling using VcsError types

### Layer 5: vcs (47 lines)
**Files**:
- `src/lib.rs` (47 lines) - Facade with re-exports and convenience functions

**Created**:
- Public API facade
- Convenience function `create_service()` for easy instantiation

## Key Improvements

### 1. Proper Error Handling
**Before**: `Result<T, String>`
```rust
pub fn open(&mut self, path: &str) -> Result<(), String> {
    // ...
    Err("Not a git repository".to_string())
}
```

**After**: `Result<T, VcsError>`
```rust
pub fn open(&mut self, path: &str) -> Result<(), VcsError> {
    // ...
    Err(VcsError::NotARepository)
}
```

### 2. Async Support
**Before**: Synchronous only
```rust
pub fn status(&self) -> Result<VcsStatus, String>
```

**After**: Async API with sync implementation
```rust
#[async_trait]
pub trait VcsService {
    async fn status(&self) -> Result<VcsStatus, VcsError>;
}
```

### 3. Extensibility
**Before**: Hardcoded Git implementation
```rust
pub struct VcsManager {
    repo_path: Option<PathBuf>,
}
```

**After**: Provider-based architecture
```rust
pub trait VcsProvider: Send + Sync {
    fn status(&self) -> Result<VcsStatus, VcsError>;
}

pub struct Git2Provider { /* ... */ }
impl VcsProvider for Git2Provider { /* ... */ }
```

### 4. Separation of Concerns
**Before**: All code in single 228-line file
**After**:
- Types: vcs-common (105 lines)
- Traits: vcs-spi (32 lines) + vcs-api (34 lines)
- Implementation: vcs-core (256 lines)
- Public API: vcs (47 lines)

## Usage Comparison

### Before (Old VCS)
```rust
use vcs::VcsManager;

let mut manager = VcsManager::new();
manager.open("/path/to/repo")?;
let status = manager.status()?;
```

### After (New SWE-VCS)
```rust
use swe_vcs::{create_service, VcsService};

let mut service = create_service();
service.open("/path/to/repo").await?;
let status = service.status().await?;
```

## Dependencies

### Common Dependencies
- serde = "1.0"
- thiserror = "2.0"
- git2 = "0.19"

### New Dependencies
- async-trait = "0.1"
- tokio = { version = "1.0", features = ["sync", "rt-multi-thread"] }

## File Structure

```
crates/swe-vcs/
├── Cargo.toml                  # Workspace manifest
├── README.md                   # Architecture documentation
├── MIGRATION.md               # This file
├── vcs-common/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── types.rs
│       └── error.rs
├── vcs-spi/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       └── provider.rs
├── vcs-api/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       └── service.rs
├── vcs-core/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── git.rs
│       └── service.rs
└── vcs/
    ├── Cargo.toml
    └── src/
        └── lib.rs
```

## Verification

All packages compile successfully:
```bash
$ cargo check -p vcs-common -p vcs-spi -p vcs-api -p vcs-core -p swe-vcs
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.27s
```

## Next Steps

The old `crates/vcs/` crate remains in place for backward compatibility. To complete the migration:

1. Update `gui/backend` or other consumers to use `swe-vcs` instead of `vcs`
2. Run tests to ensure functionality is preserved
3. Remove the old `crates/vcs/` crate after all consumers are migrated
4. Update workspace dependencies to reference `swe-vcs`

## Migration Status

- [x] Create SEA structure for swe-vcs
- [x] Migrate types and errors
- [x] Create provider trait (VcsProvider)
- [x] Create service trait (VcsService)
- [x] Implement Git2Provider
- [x] Implement DefaultVcsService
- [x] Create facade layer
- [x] Verify compilation
- [ ] Update consumers (gui/backend, etc.)
- [ ] Add tests
- [ ] Remove old vcs crate
