# swe-vcs Data Flow Architecture

> **TLDR:** Version control operations flow from Frontend through Tauri Backend to SEA-layered core. Data transforms from React events to Tauri commands to async service API to sync provider trait to Git2 library, with results serialized back through the same layers.

## Table of Contents
- [Overview](#overview)
- [Data Flow Diagram](#data-flow-diagram)
- [Layer-by-Layer Flow](#layer-by-layer-flow)
- [git_status Example](#git_status-example)
- [Data Transformations](#data-transformations)
- [File References](#file-references)

## Overview

The `swe-vcs` module implements version control operations using the SEA (Stratified Encapsulation Architecture) pattern. Data flows through 5 distinct layers, with each layer transforming data to match its abstraction level. The module uses libgit2 (via `git2-rs`) for Git operations.

## Data Flow Diagram

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              FRONTEND                                        │
│                         gui/frontend/src/                                    │
│  ┌──────────────────┐  ┌──────────────────┐  ┌──────────────────┐           │
│  │ SourceControl.tsx│  │  useGitStatus()  │  │  gitStore (?)    │           │
│  │  - UI Component  │  │  - React Hook    │  │  - State Mgmt    │           │
│  │  - Renders UI    │  │  - Calls invoke  │  │  - Zustand       │           │
│  └────────┬─────────┘  └────────┬─────────┘  └────────┬─────────┘           │
│           │                     │                      │                     │
│           └─────────────────────┼──────────────────────┘                     │
│                                 │                                            │
│                                 │ invoke("git_status", {repo_path})          │
│                                 │ JSON over Tauri IPC                        │
└─────────────────────────────────┼────────────────────────────────────────────┘
                                  │
                                  ▼
┌─────────────────────────────────┼────────────────────────────────────────────┐
│                              BACKEND                                         │
│                      gui/backend/src/commands/                               │
│                                 │                                            │
│  ┌──────────────────────────────▼────────────────────────────────┐          │
│  │           source_control/status.rs                            │          │
│  │                                                                │          │
│  │  #[tauri::command]                                             │          │
│  │  pub async fn git_status(repo_path: String)                   │          │
│  │    -> Result<GitStatus, String> {                             │          │
│  │                                                                │          │
│  │    let mut provider = Git2Provider::new();                    │          │
│  │    provider.open(&repo_path)?;                                │          │
│  │    let status = provider.status()?;                           │          │
│  │                                                                │          │
│  │    // Transform VcsStatus -> GitStatus (frontend format)      │          │
│  │    Ok(GitStatus { ... })                                      │          │
│  │  }                                                             │          │
│  └────────────────────────────────┬───────────────────────────────┘          │
│                                   │                                          │
└───────────────────────────────────┼──────────────────────────────────────────┘
                                    │ use swe_vcs::*
                                    ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                        CORE - SEA LAYERS                                     │
│                      crates/swe-vcs/                                         │
│                                                                              │
│  ┌──────────────────────────────────────────────────────────────────┐       │
│  │  L5: FACADE (vcs/src/lib.rs)                                     │       │
│  │                                                                   │       │
│  │  pub fn create_service() -> impl VcsService {                    │       │
│  │      DefaultVcsService::new(Git2Provider::new())                 │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  Re-exports: VcsService, VcsProvider, Git2Provider, types        │       │
│  └───────────────────────────────┬───────────────────────────────────┘       │
│                                  │                                           │
│  ┌───────────────────────────────▼───────────────────────────────────┐       │
│  │  L4: CORE (vcs-core/src/service.rs)                              │       │
│  │                                                                   │       │
│  │  pub struct DefaultVcsService<P: VcsProvider> {                  │       │
│  │      provider: tokio::sync::Mutex<P>,                            │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  #[async_trait]                                                  │       │
│  │  impl VcsService for DefaultVcsService<P> {                      │       │
│  │      async fn status(&self) -> Result<VcsStatus, VcsError> {    │       │
│  │          let provider = self.provider.lock().await;              │       │
│  │          task::block_in_place(|| provider.status())              │       │
│  │      }                                                            │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  // Wraps sync provider in async interface                       │       │
│  │  // Uses tokio::task::block_in_place for sync calls              │       │
│  └───────────────────────────────┬───────────────────────────────────┘       │
│                                  │                                           │
│  ┌───────────────────────────────▼───────────────────────────────────┐       │
│  │  L3: API (vcs-api/src/service.rs)                                │       │
│  │                                                                   │       │
│  │  #[async_trait]                                                  │       │
│  │  pub trait VcsService: Send + Sync {                             │       │
│  │      async fn open(&mut self, path: &str)                        │       │
│  │          -> Result<(), VcsError>;                                │       │
│  │      async fn status(&self)                                      │       │
│  │          -> Result<VcsStatus, VcsError>;                         │       │
│  │      async fn stage(&self, paths: &[String])                     │       │
│  │          -> Result<(), VcsError>;                                │       │
│  │      async fn commit(&self, message: &str)                       │       │
│  │          -> Result<Commit, VcsError>;                            │       │
│  │      async fn log(&self, limit: usize)                           │       │
│  │          -> Result<Vec<Commit>, VcsError>;                       │       │
│  │      async fn diff(&self, path: Option<&str>)                    │       │
│  │          -> Result<Vec<FileDiff>, VcsError>;                     │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  // Consumer-facing async API                                    │       │
│  └───────────────────────────────┬───────────────────────────────────┘       │
│                                  │                                           │
│  ┌───────────────────────────────▼───────────────────────────────────┐       │
│  │  L2: SPI (vcs-spi/src/provider.rs)                               │       │
│  │                                                                   │       │
│  │  pub trait VcsProvider: Send + Sync {                            │       │
│  │      fn open(&mut self, path: &str) -> Result<(), VcsError>;    │       │
│  │      fn status(&self) -> Result<VcsStatus, VcsError>;           │       │
│  │      fn stage(&self, paths: &[String]) -> Result<(), VcsError>; │       │
│  │      fn commit(&self, message: &str) -> Result<Commit, VcsError>;│       │
│  │      fn log(&self, limit: usize) -> Result<Vec<Commit>, VcsError>;│      │
│  │      fn diff(&self, path: Option<&str>)                          │       │
│  │          -> Result<Vec<FileDiff>, VcsError>;                     │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  // Sync trait for VCS implementations                           │       │
│  └───────────────────────────────┬───────────────────────────────────┘       │
│                                  │                                           │
│  ┌───────────────────────────────▼───────────────────────────────────┐       │
│  │  L4: CORE IMPL (vcs-core/src/git.rs)                             │       │
│  │                                                                   │       │
│  │  pub struct Git2Provider {                                       │       │
│  │      repo_path: Option<PathBuf>,                                 │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  impl VcsProvider for Git2Provider {                             │       │
│  │      fn status(&self) -> Result<VcsStatus, VcsError> {          │       │
│  │          let repo = git2::Repository::open(repo_path)?;          │       │
│  │          let head = repo.head()?;                                │       │
│  │          let branch = head.shorthand()...;                       │       │
│  │          let statuses = repo.statuses(None)?;                    │       │
│  │                                                                   │       │
│  │          // Transform git2::Statuses -> VcsStatus                │       │
│  │          Ok(VcsStatus {                                          │       │
│  │              branch,                                              │       │
│  │              files: vec![...],                                    │       │
│  │              ahead: 0,                                            │       │
│  │              behind: 0,                                           │       │
│  │          })                                                       │       │
│  │      }                                                            │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  // libgit2 wrapper implementation                               │       │
│  └───────────────────────────────┬───────────────────────────────────┘       │
│                                  │                                           │
│  ┌───────────────────────────────▼───────────────────────────────────┐       │
│  │  L1: COMMON (vcs-common/src/types.rs)                            │       │
│  │                                                                   │       │
│  │  #[derive(Debug, Clone, Serialize, Deserialize)]                │       │
│  │  pub struct VcsStatus {                                          │       │
│  │      pub branch: String,                                         │       │
│  │      pub files: Vec<FileStatusEntry>,                            │       │
│  │      pub ahead: u32,                                             │       │
│  │      pub behind: u32,                                            │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  #[derive(Debug, Clone, Serialize, Deserialize)]                │       │
│  │  pub struct FileStatusEntry {                                    │       │
│  │      pub path: String,                                           │       │
│  │      pub status: FileStatus,                                     │       │
│  │      pub staged: bool,                                           │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  #[derive(Debug, Clone, Serialize, Deserialize)]                │       │
│  │  pub enum FileStatus {                                           │       │
│  │      Modified, Added, Deleted, Renamed, Copied,                 │       │
│  │      Untracked, Ignored, Conflicted, Unchanged,                 │       │
│  │  }                                                                │       │
│  │                                                                   │       │
│  │  // Shared types, errors                                         │       │
│  └───────────────────────────────────────────────────────────────────┘       │
│                                                                              │
└──────────────────────────────────┬───────────────────────────────────────────┘
                                   │
                                   ▼
                              ┌────────────┐
                              │   libgit2  │
                              │  (git2-rs) │
                              └────────────┘
```

## Layer-by-Layer Flow

### Frontend → Backend (Tauri IPC)

**Data In:** JavaScript/TypeScript objects
```typescript
invoke("git_status", { repo_path: "/path/to/repo" })
```

**Data Out:** JSON serialized via Serde
```typescript
{
  branch: "main",
  staged: [...],
  unstaged: [...],
  untracked: [...]
}
```

**Transform:** TypeScript types ↔ JSON ↔ Rust types

### Backend → Core (Function Call)

**Location:** `gui/backend/src/commands/source_control/status.rs`

**Data Transform:**
```rust
// Backend receives String
let repo_path: String = "...";

// Creates provider directly (no service wrapper in current impl)
let mut provider = Git2Provider::new();
provider.open(&repo_path)?;
let status: VcsStatus = provider.status()?;

// Transform VcsStatus -> GitStatus (frontend-specific format)
let git_status = GitStatus {
    branch: status.branch,
    staged: files_to_staged(&status.files),
    unstaged: files_to_unstaged(&status.files),
    untracked: files_to_untracked(&status.files),
};
```

### L5 Facade → L4 Core (Type Alias)

**Location:** `crates/swe-vcs/vcs/src/lib.rs`

```rust
// Convenience function for creating service
pub fn create_service() -> impl VcsService {
    DefaultVcsService::new(Git2Provider::new())
}

// Re-exports all public APIs
pub use vcs_api::*;
pub use vcs_core::{DefaultVcsService, Git2Provider};
```

### L3 API → L4 Core (Async Wrapper)

**Location:** `crates/swe-vcs/vcs-core/src/service.rs`

```rust
// Async trait implementation
#[async_trait]
impl<P: VcsProvider> VcsService for DefaultVcsService<P> {
    async fn status(&self) -> Result<VcsStatus, VcsError> {
        let provider = self.provider.lock().await;
        // Convert sync call to async using block_in_place
        task::block_in_place(|| provider.status())
    }
}
```

**Transform:** Async API → Sync implementation via `tokio::task::block_in_place`

### L2 SPI → L4 Implementation (Trait Call)

**Location:** `crates/swe-vcs/vcs-core/src/git.rs`

```rust
impl VcsProvider for Git2Provider {
    fn status(&self) -> Result<VcsStatus, VcsError> {
        let repo_path = self.repo_path.as_ref()
            .ok_or(VcsError::NoRepositoryOpened)?;

        let repo = git2::Repository::open(repo_path)?;

        // Get branch name
        let head = repo.head().ok();
        let branch = head
            .and_then(|h| h.shorthand().map(|s| s.to_string()))
            .unwrap_or_else(|| "HEAD".to_string());

        // Get file statuses
        let mut files = Vec::new();
        if let Ok(statuses) = repo.statuses(None) {
            for entry in statuses.iter() {
                let status = entry.status();
                // Transform git2::Status -> FileStatus
                let file_status = if status.is_wt_new() {
                    FileStatus::Untracked
                } else if status.is_wt_modified() {
                    FileStatus::Modified
                } else if status.is_wt_deleted() {
                    FileStatus::Deleted
                } // ... more status checks

                files.push(FileStatusEntry {
                    path: entry.path().unwrap_or("").to_string(),
                    status: file_status,
                    staged: status.is_index_new() || status.is_index_modified(),
                });
            }
        }

        Ok(VcsStatus {
            branch,
            files,
            ahead: 0,    // TODO: Calculate ahead/behind
            behind: 0,
        })
    }
}
```

## git_status Example

Complete request/response cycle:

```
1. USER ACTION
   └─> User clicks "Refresh" in Source Control panel

2. FRONTEND (React)
   └─> SourceControl.tsx calls useGitStatus hook
       └─> Hook invokes: invoke("git_status", { repo_path: "/workspace" })

3. TAURI IPC LAYER
   └─> Serializes to JSON, sends over IPC channel

4. BACKEND (Tauri Command)
   └─> gui/backend/src/commands/source_control/status.rs::git_status()
       ├─> Receives: String (repo_path)
       ├─> Creates: Git2Provider::new()
       ├─> Calls: provider.open(&repo_path)
       └─> Calls: provider.status()

5. CORE LAYER (SEA Pattern)
   └─> crates/swe-vcs/vcs-core/src/git.rs
       ├─> Git2Provider::status()
       ├─> Opens: git2::Repository::open(repo_path)
       ├─> Gets: repo.head(), repo.statuses()
       └─> Transforms: git2 types -> VcsStatus

6. RETURN PATH (Same layers reversed)
   └─> VcsStatus (L1 types)
       └─> Return Result<VcsStatus, VcsError> (L2 SPI)
           └─> Backend transforms to GitStatus
               └─> Serde serializes to JSON
                   └─> Tauri IPC sends to Frontend
                       └─> React updates UI

DATA FLOW:
   git2::StatusEntry → FileStatusEntry → GitFileStatus → JSON → React State
```

## Data Transformations

### 1. git2 → VcsStatus (Core Layer)

```rust
// libgit2 types
git2::Status (bitflags)
  ├─> .is_wt_new() → FileStatus::Untracked
  ├─> .is_wt_modified() → FileStatus::Modified
  ├─> .is_wt_deleted() → FileStatus::Deleted
  ├─> .is_index_new() → staged: true
  └─> .is_index_modified() → staged: true

git2::Reference
  └─> .shorthand() → branch: String

// Output: VcsStatus
VcsStatus {
    branch: String,
    files: Vec<FileStatusEntry>,
    ahead: u32,
    behind: u32,
}
```

### 2. VcsStatus → GitStatus (Backend)

```rust
// Input: VcsStatus from core
VcsStatus {
    branch: "main",
    files: [
        FileStatusEntry {
            path: "src/main.rs",
            status: Modified,
            staged: false,
        },
        FileStatusEntry {
            path: "README.md",
            status: Modified,
            staged: true,
        },
    ],
    ahead: 0,
    behind: 0,
}

// Output: GitStatus for frontend
GitStatus {
    branch: "main",
    staged: [
        GitFileStatus {
            path: "README.md",
            status: "Modified",
        },
    ],
    unstaged: [
        GitFileStatus {
            path: "src/main.rs",
            status: "Modified",
        },
    ],
    untracked: [],
}
```

### 3. GitStatus → JSON (Serde)

```json
{
  "branch": "main",
  "staged": [
    {
      "path": "README.md",
      "status": "Modified"
    }
  ],
  "unstaged": [
    {
      "path": "src/main.rs",
      "status": "Modified"
    }
  ],
  "untracked": []
}
```

### 4. JSON → TypeScript (Frontend)

```typescript
interface GitStatus {
  branch: string;
  staged: GitFileStatus[];
  unstaged: GitFileStatus[];
  untracked: string[];
}

// React state update
setStatus({
  branch: "main",
  staged: [...],
  unstaged: [...],
  untracked: [],
});
```

## File References

### Frontend (GUI)
- **Components:** `gui/frontend/src/components/SourceControl.tsx` (expected location)
- **Hooks:** `gui/frontend/src/hooks/useGitStatus.ts` (expected location)

### Backend (Tauri)
- **Commands:** `gui/backend/src/commands/source_control/status.rs`
- **Command Entry:** `gui/backend/src/commands/source_control/mod.rs`

### Core (SEA Pattern)
- **L5 Facade:** `crates/swe-vcs/vcs/src/lib.rs`
- **L4 Core Service:** `crates/swe-vcs/vcs-core/src/service.rs`
- **L4 Core Provider:** `crates/swe-vcs/vcs-core/src/git.rs`
- **L3 API Trait:** `crates/swe-vcs/vcs-api/src/service.rs`
- **L2 SPI Trait:** `crates/swe-vcs/vcs-spi/src/provider.rs`
- **L1 Common Types:** `crates/swe-vcs/vcs-common/src/types.rs`
- **L1 Common Errors:** `crates/swe-vcs/vcs-common/src/error.rs`

### External Dependencies
- **libgit2:** Via `git2-rs` crate
- **Async Runtime:** `tokio` for async/await
- **Serialization:** `serde` for JSON serialization
