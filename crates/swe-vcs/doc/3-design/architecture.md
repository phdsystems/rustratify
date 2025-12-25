# swe-vcs Architecture

> **TLDR:** swe-vcs follows the SEA (Structurally-Extensible Architecture) framework with 5 distinct layers providing a clean separation between VCS abstraction (L1-L3) and Git implementation (L4), unified through a facade (L5) for easy consumption.

## Table of Contents
- [Overview](#overview)
- [SEA 5-Layer Structure](#sea-5-layer-structure)
- [Layer Responsibilities](#layer-responsibilities)
- [Data Flow](#data-flow)
- [Key Components](#key-components)
- [Design Decisions](#design-decisions)

## Overview

swe-vcs is a version control system abstraction designed to provide a consistent, type-safe API for VCS operations. The architecture separates concerns across 5 layers, enabling:

- **Provider Independence**: Easily swap Git for other VCS systems
- **Dual APIs**: Both sync (provider) and async (service) interfaces
- **Type Safety**: Strong typing with comprehensive error handling
- **Testability**: Trait-based design enables easy mocking
- **Extensibility**: Adding new features or providers is straightforward

## SEA 5-Layer Structure

```
┌─────────────────────────────────────────────────────┐
│              vcs (L5: Facade)                       │
│  - Re-exports from vcs-core, vcs-api, vcs-common    │
│  - Single entry point for consumers                 │
│  - No business logic                                │
└─────────────────────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────┐
│           vcs-core (L4: Core)                       │
│                                                     │
│  Git2Provider (implements VcsProvider)              │
│  ├─ open(): Validate and open Git repository       │
│  ├─ status(): Get working tree status              │
│  ├─ stage(): Add files to index                    │
│  ├─ commit(): Create commit from staged changes    │
│  ├─ log(): Retrieve commit history                 │
│  └─ diff(): Get file diffs (stub)                  │
│                                                     │
│  DefaultVcsService (implements VcsService)          │
│  ├─ Wraps any VcsProvider                          │
│  ├─ Provides async API via tokio                   │
│  └─ Uses block_in_place for sync operations        │
└─────────────────────────────────────────────────────┘
                         │
             ┌───────────┴───────────┐
             ▼                       ▼
┌──────────────────────┐   ┌──────────────────────┐
│  vcs-api (L3: API)   │   │  vcs-spi (L2: SPI)   │
│                      │   │                      │
│  trait VcsService    │   │  trait VcsProvider   │
│  ├─ async fn open()  │   │  ├─ fn open()        │
│  ├─ async fn status()│   │  ├─ fn status()      │
│  ├─ async fn stage() │   │  ├─ fn stage()       │
│  ├─ async fn commit()│   │  ├─ fn commit()      │
│  ├─ async fn log()   │   │  ├─ fn log()         │
│  └─ async fn diff()  │   │  └─ fn diff()        │
│                      │   │                      │
│  Consumer-facing API │   │  Provider contracts  │
└──────────────────────┘   └──────────────────────┘
             │                       │
             └───────────┬───────────┘
                         ▼
┌─────────────────────────────────────────────────────┐
│         vcs-common (L1: Common)                     │
│                                                     │
│  Types:                                             │
│  ├─ VcsStatus: Branch + file changes               │
│  ├─ FileStatusEntry: Path + status + staged flag   │
│  ├─ FileStatus: Modified/Added/Deleted/etc.        │
│  ├─ Commit: Id + message + author + timestamp      │
│  ├─ FileDiff: Path + hunks                         │
│  └─ DiffHunk: Line ranges + content                │
│                                                     │
│  Errors:                                            │
│  └─ VcsError: Rich error types for all operations  │
└─────────────────────────────────────────────────────┘
```

## Layer Responsibilities

### L1: Common (vcs-common)
**Purpose:** Shared data types and models used across all layers.

**Contents:**
- **Types (types.rs)**:
  - `FileStatus`: Enum for file states (Modified, Added, Deleted, Untracked, etc.)
  - `VcsStatus`: Repository status with branch name and file changes
  - `FileStatusEntry`: Individual file with path, status, and staging state
  - `Commit`: Commit metadata (id, message, author, email, timestamp, parents)
  - `FileDiff`: File diff with path and hunks
  - `DiffHunk`: Diff hunk with line ranges and content

- **Errors (error.rs)**:
  - `VcsError`: Comprehensive error enum using thiserror
  - Error variants: NotARepository, NoRepositoryOpened, FailedToOpen, FailedToStage, etc.

**Dependencies:** None (serde, thiserror for derives)

**Why Separate?** Common types are used by both API and SPI layers, creating a dependency-free foundation.

### L2: SPI (vcs-spi)
**Purpose:** Service Provider Interface - defines contracts for VCS implementations.

**Contents:**
- **trait VcsProvider** (provider.rs):
  - Synchronous trait for direct VCS operations
  - Methods: `open()`, `status()`, `stage()`, `unstage()`, `commit()`, `log()`, `diff()`
  - Returns `Result<T, VcsError>` for all operations
  - Requires `Send + Sync` for thread safety

**Dependencies:** vcs-common (for types and errors)

**Why Sync?**
- Direct VCS operations are inherently blocking (filesystem, git2)
- Keeping provider sync simplifies implementation
- Async layer wraps sync operations as needed

**Design:** Trait-based to allow multiple implementations (Git2Provider, future HgProvider, etc.)

### L3: API (vcs-api)
**Purpose:** Consumer-facing async API that applications use.

**Contents:**
- **trait VcsService** (service.rs):
  - Async trait using `#[async_trait]`
  - Same method signatures as VcsProvider but async
  - Methods: `async fn open()`, `async fn status()`, etc.
  - Returns `Result<T, VcsError>` for all operations
  - Requires `Send + Sync` for async runtime compatibility

**Dependencies:** vcs-common, async-trait

**Why Async?**
- Integrates with modern Rust async ecosystems (tokio, axum, tauri)
- Enables concurrent operations without blocking
- Future-proofs for remote VCS operations (fetch, push, clone)
- Allows batching and caching strategies

**Design:** Separate from SPI to allow different evolution paths for consumers vs implementers.

### L4: Core (vcs-core)
**Purpose:** Concrete implementations of both SPI and API traits.

**Contents:**

#### Git2Provider (git.rs)
Implements `VcsProvider` using libgit2 (git2-rs).

**Fields:**
- `repo_path: Option<PathBuf>`: Currently opened repository path

**Implementation Details:**

- **open()**:
  - Validates `.git` directory exists
  - Stores path for subsequent operations
  - Returns `NotARepository` if `.git` missing

- **status()**:
  - Opens repository via git2
  - Retrieves HEAD reference for branch name
  - Walks status entries, mapping git2 status flags to `FileStatus`
  - Filters out unchanged/ignored files
  - Returns `VcsStatus` with branch and files

- **stage()**:
  - Opens repository and index
  - Adds each path to index via `index.add_path()`
  - Writes index to disk
  - Returns error with path context on failure

- **unstage()**: Stub implementation (returns Ok)

- **commit()**:
  - Gets repository signature from git config
  - Writes current index as tree
  - Creates commit with message, tree, and parent commits
  - Returns `Commit` with full metadata

- **log()**:
  - Creates revwalk from HEAD
  - Iterates up to `limit` commits
  - Extracts commit metadata
  - Returns `Vec<Commit>` in reverse chronological order

- **diff()**: Stub implementation (returns empty vec)

**Error Handling:**
- Uses `?` operator for git2 errors
- Maps git2 errors to `VcsError` variants with context
- Checks for `repo_path` before all operations

#### DefaultVcsService (service.rs)
Implements `VcsService` by wrapping any `VcsProvider`.

**Fields:**
- `provider: tokio::sync::Mutex<P>`: Mutex-protected provider

**Implementation Details:**

- **Design Pattern**: Async wrapper over sync provider
- **Concurrency**: Uses `Mutex` to ensure safe concurrent access
- **Blocking**: Uses `tokio::task::block_in_place()` to run sync operations
- **Generic**: Works with any `P: VcsProvider + 'static`

**Each Method:**
1. Acquires mutex lock on provider
2. Clones parameters for 'static lifetime
3. Calls `block_in_place()` with sync provider method
4. Returns result

**Dependencies:** vcs-common, vcs-spi, vcs-api, git2, tokio, async-trait

### L5: Facade (vcs)
**Purpose:** Single entry point re-exporting public API.

**Contents (lib.rs):**
```rust
// Re-export core implementations
pub use vcs_core::{DefaultVcsService, Git2Provider};

// Re-export service trait
pub use vcs_api::VcsService;

// Re-export provider trait
pub use vcs_spi::VcsProvider;

// Re-export common types
pub use vcs_common::{
    Commit, DiffHunk, FileDiff, FileStatus,
    FileStatusEntry, VcsError, VcsStatus,
};
```

**Dependencies:** All other layers

**Why Facade?**
- Simplifies consumption (single import)
- Hides internal crate structure
- Provides stability (internal refactoring doesn't affect imports)

## Data Flow

### 1. Opening a Repository

```
User Code
    │
    ├─> Sync: Git2Provider::open("/path")
    │       │
    │       ├─> Check .git exists
    │       ├─> Store repo_path
    │       └─> Return Ok(()) or VcsError
    │
    └─> Async: DefaultVcsService::open("/path")
            │
            ├─> Lock provider mutex
            ├─> block_in_place { provider.open() }
            └─> Return result
```

### 2. Getting Repository Status

```
User Code
    │
    ├─> service.status()
    │       │
    │       └─> Lock provider mutex
    │               │
    │               └─> block_in_place {
    │                       │
    │                       └─> provider.status()
    │                               │
    │                               ├─> git2::Repository::open()
    │                               ├─> repo.head() → branch
    │                               ├─> repo.statuses()
    │                               ├─> Map git2::Status → FileStatus
    │                               ├─> Build VcsStatus
    │                               └─> Return VcsStatus
    │                   }
    │
    └─> Returns VcsStatus { branch, files }
```

### 3. Stage-Commit Workflow

```
User Code
    │
    ├─> service.stage(&["file.txt"])
    │       │
    │       └─> provider.stage()
    │               │
    │               ├─> repo.index()
    │               ├─> index.add_path("file.txt")
    │               └─> index.write()
    │
    ├─> service.commit("message")
    │       │
    │       └─> provider.commit()
    │               │
    │               ├─> repo.signature()
    │               ├─> index.write_tree()
    │               ├─> repo.find_tree()
    │               ├─> repo.head() → parent
    │               ├─> repo.commit(tree, parents)
    │               └─> Return Commit { id, message, ... }
    │
    └─> Returns Commit
```

### 4. Retrieving Commit Log

```
User Code
    │
    └─> service.log(10)
            │
            └─> provider.log(10)
                    │
                    ├─> repo.revwalk()
                    ├─> revwalk.push_head()
                    ├─> Iterate .take(10)
                    ├─> For each OID:
                    │   ├─> repo.find_commit(oid)
                    │   └─> Extract metadata → Commit
                    └─> Return Vec<Commit>
```

## Key Components

### Git2Provider

The heart of the Git integration.

**Stateful Design:**
- Stores `repo_path` after opening
- All operations check for opened repository
- Returns `NoRepositoryOpened` if not opened

**git2 Integration:**
- Uses `git2::Repository` for all operations
- Maps git2 status flags to custom `FileStatus` enum
- Handles git2 errors gracefully with context

**Performance:**
- Reopens repository for each operation (stateless git2)
- Could be optimized with repository caching
- Status operation filters out unchanged/ignored files

### DefaultVcsService

Async wrapper providing non-blocking API.

**Threading Model:**
- Uses `tokio::sync::Mutex` for provider access
- `block_in_place()` prevents blocking tokio runtime
- Safe for concurrent access from multiple tasks

**Generic Design:**
- Works with any `P: VcsProvider`
- Not tied to Git2Provider
- Enables future providers without code changes

**Trade-offs:**
- Mutex adds slight overhead
- `block_in_place()` requires multi-thread runtime
- Simpler than spawning separate tasks

### Type System

**FileStatus:**
- Enum covering all git status states
- Derived: Debug, Clone, Serialize, Deserialize, PartialEq
- Used in pattern matching for clear status handling

**VcsStatus:**
- Aggregates repository state
- Branch name (String) for current branch
- Files (Vec<FileStatusEntry>) for changes
- Ahead/Behind (u32) for remote tracking (currently 0)

**Commit:**
- Immutable record of commit metadata
- Parents (Vec<String>) for commit graph
- Timestamp (i64) as Unix epoch

**VcsError:**
- Uses thiserror for automatic error traits
- Variant per failure mode
- Stores context (paths, messages) for debugging

## Design Decisions

### Why SEA Framework?

**Modularity:**
- Clear boundaries between layers
- Each layer has single responsibility
- Easy to understand and navigate

**Testability:**
- Traits enable mocking at any layer
- Integration tests use real Git2Provider
- Unit tests can mock VcsProvider

**Extensibility:**
- New providers implement VcsProvider
- New service wrappers implement VcsService
- Common types shared across implementations

**Maintainability:**
- Changes isolated to specific layers
- API stability through facade
- Internal refactoring safe

### Why Both Sync and Async?

**Sync (VcsProvider):**
- Matches git2 API (inherently blocking)
- Simpler implementation
- Better performance for CLI tools
- Easier to reason about

**Async (VcsService):**
- Integrates with async ecosystems
- Enables concurrent operations
- Future-proofs for network operations
- Better for GUI/server applications

**Together:**
- Best of both worlds
- Use sync for performance-critical paths
- Use async for responsive UIs

### Why Separate SPI and API?

**Different Audiences:**
- SPI: For implementers (Git2Provider, future HgProvider)
- API: For consumers (GUI, CLI, backend)

**Evolution:**
- API can add helper methods without affecting SPI
- SPI can add optional methods with default impls
- Changes isolated to relevant audience

**Clarity:**
- Makes roles explicit
- Documents intended usage
- Prevents confusion

### Why libgit2 (git2-rs)?

**Alternatives Considered:**
- **git CLI**: Slower, parsing overhead, version dependencies
- **gitoxide**: Pure Rust, less mature, fewer features
- **git2-rs**: Proven, fast, feature-complete

**Benefits:**
- No external dependencies (embedded libgit2)
- Fast native operations
- Rich API covering all git operations
- Battle-tested (used by cargo, etc.)

**Trade-offs:**
- C dependency (libgit2)
- Sync-only API (addressed by service layer)
- Larger binary size

### Why Mutex in DefaultVcsService?

**Alternatives Considered:**
- **No synchronization**: Unsafe, data races
- **RwLock**: Overkill, all operations are writes (modify provider state)
- **Arc<Mutex>**: Needed, but service owns provider

**Choice:**
- `tokio::sync::Mutex` for async-aware locking
- Owned provider (not Arc) since service isn't cloned
- Simple, correct, sufficient performance

### Why block_in_place()?

**Alternatives Considered:**
- **spawn_blocking()**: Overhead of task spawning, channel communication
- **Direct call**: Blocks tokio runtime, deadlocks possible
- **block_in_place()**: Tells runtime to handle blocking work

**Benefits:**
- Runtime-aware blocking
- No spawning overhead
- Correct behavior with multi-thread runtime
- Recommended by tokio for this pattern

**Requirements:**
- Must use multi-thread runtime (not current_thread)
- Tests must specify `#[tokio::test(flavor = "multi_thread")]`

### Why Store repo_path in Git2Provider?

**Alternatives:**
- **Store git2::Repository**: Lifetime issues, not Send/Sync
- **Reopen every operation**: Current implementation (stateless git2)
- **Store path + cache Repository**: Complex lifetime management

**Current Approach:**
- Store path, reopen for each operation
- Simpler, safer (no lifetime issues)
- git2::Repository::open() is fast (caches internally)

**Trade-off:**
- Slight overhead from reopening
- Could cache Repository in a Mutex if needed
- Current performance is acceptable

### Future Optimizations

1. **Repository Caching**: Cache opened git2::Repository
2. **Async git2**: Wrapper to make git2 truly async
3. **Batch Operations**: Stage/commit multiple files efficiently
4. **Remote Operations**: Fetch, push, clone support
5. **Alternative Providers**: Mercurial, SVN implementations
6. **Diff Implementation**: Complete diff/patch functionality
