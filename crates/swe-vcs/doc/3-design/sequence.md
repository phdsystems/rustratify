# VCS Call Sequences

> **TLDR:** Documents the actual call sequences through the swe-vcs layers - from Tauri backend commands to Git2Provider. Shows how each VCS operation flows through the SEA architecture: Backend → vcs-spi::VcsProvider → vcs-core::Git2Provider → git2 library.

## Table of Contents
- [Overview](#overview)
- [Status Operations](#status-operations)
  - [git_status Sequence](#git_status-sequence)
  - [git_branch Sequence](#git_branch-sequence)
  - [git_diff Sequence](#git_diff-sequence)
- [Staging Operations](#staging-operations)
  - [git_stage Sequence](#git_stage-sequence)
  - [git_unstage Sequence](#git_unstage-sequence)
- [Architecture Layers](#architecture-layers)

## Overview

The swe-vcs module follows the SEA (Separation of Extension from API) pattern with these layers:

- **L1 (Common)**: vcs-common - Types, errors
- **L2 (SPI)**: vcs-spi - VcsProvider trait
- **L3 (API)**: vcs-api - VcsService trait (async wrapper)
- **L4 (Core)**: vcs-core - Git2Provider implementation
- **L5 (Facade)**: vcs - Public re-exports

The backend commands in `gui/backend/src/commands/source_control/` use the VcsProvider trait directly (synchronous), not the async VcsService, because Tauri commands handle async at the command level.

## Status Operations

### git_status Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
                            gui/backend/src/                crates/swe-vcs/
                            commands/source_control/
                            status.rs

                            git_status(repo_path)
                                │
                                │                           vcs-core/src/git.rs
                                │ Git2Provider::new()
                                ├──────────────────────────> Git2Provider { repo_path: None }
                                │
                                │ provider.open(repo_path)
                                ├──────────────────────────> impl VcsProvider::open()
                                │                              │
                                │                              │ Check .git exists
                                │                              │ Set self.repo_path
                                │<─────────────────────────── Ok(())
                                │
                                │ provider.status()
                                ├──────────────────────────> impl VcsProvider::status()
                                │                              │
                                │                              │ git2::Repository::open()
                                │                              │ repo.head().shorthand()
                                │                              │ repo.statuses(None)
                                │                              │ Iterate status entries:
                                │                              │   - Map git2 flags to FileStatus
                                │                              │   - Create FileStatusEntry
                                │                              │   - Detect staged vs unstaged
                                │<─────────────────────────── VcsStatus {
                                │                               branch, files, ahead, behind
                                │                             }
                                │
                                │ Process into GitStatus:
                                │   - Separate staged files
                                │   - Separate unstaged files
                                │   - Extract untracked files
                                │
                                │ Return
                                ├──────────────────────────> GitStatus {
                                                               branch, staged, unstaged, untracked
                                                             }
```

**Key Files:**
- `/home/adentic/swe-studio/gui/backend/src/commands/source_control/status.rs:21-56` - `git_status()` command
- `/home/adentic/swe-studio/crates/swe-vcs/vcs-spi/src/provider.rs:12` - `VcsProvider::status()` trait method
- `/home/adentic/swe-studio/crates/swe-vcs/vcs-core/src/git.rs:33-82` - `Git2Provider::status()` implementation

**Flow:**
1. Backend creates new Git2Provider
2. Opens repository at given path (validates .git exists)
3. Calls status() which uses git2 library
4. git2 returns raw status flags
5. Git2Provider maps to FileStatus enum (Untracked, Modified, Deleted, Added, etc.)
6. Backend transforms VcsStatus into GitStatus with separated staged/unstaged/untracked arrays

### git_branch Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
                            gui/backend/src/                crates/swe-vcs/
                            commands/source_control/
                            status.rs

                            git_branch(repo_path)
                                │
                                │ Git2Provider::new()
                                ├──────────────────────────> Git2Provider { repo_path: None }
                                │
                                │ provider.open(repo_path)
                                ├──────────────────────────> impl VcsProvider::open()
                                │<─────────────────────────── Ok(())
                                │
                                │ provider.status()
                                ├──────────────────────────> impl VcsProvider::status()
                                │<─────────────────────────── VcsStatus { branch, ... }
                                │
                                │ Extract branch name
                                │
                                │ Return
                                ├──────────────────────────> Some(branch)
```

**Key Files:**
- `/home/adentic/swe-studio/gui/backend/src/commands/source_control/status.rs:59-64` - `git_branch()` command
- `/home/adentic/swe-studio/crates/swe-vcs/vcs-core/src/git.rs:39-42` - Branch extraction from `repo.head()`

**Note:** Reuses status() call to get branch name.

### git_diff Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
                            gui/backend/src/                crates/swe-vcs/
                            commands/source_control/
                            status.rs

                            git_diff(repo_path, file_path)
                                │
                                │ Git2Provider::new()
                                ├──────────────────────────> Git2Provider { repo_path: None }
                                │
                                │ provider.open(repo_path)
                                ├──────────────────────────> impl VcsProvider::open()
                                │<─────────────────────────── Ok(())
                                │
                                │ provider.diff(file_path)
                                ├──────────────────────────> impl VcsProvider::diff()
                                │<─────────────────────────── Vec<FileDiff> (stub - empty)
                                │
                                │ Format output
                                │   For each diff:
                                │     - Path header
                                │     - Hunk content
                                │
                                │ Return
                                ├──────────────────────────> String (formatted diff)
```

**Key Files:**
- `/home/adentic/swe-studio/gui/backend/src/commands/source_control/status.rs:67-81` - `git_diff()` command
- `/home/adentic/swe-studio/crates/swe-vcs/vcs-core/src/git.rs:183-186` - `Git2Provider::diff()` stub

**Note:** Currently returns empty Vec - implementation pending.

## Staging Operations

### git_stage Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
                            gui/backend/src/                crates/swe-vcs/
                            commands/source_control/
                            staging.rs

                            git_stage(repo_path, files)
                                │
                                │ Git2Provider::new()
                                ├──────────────────────────> Git2Provider { repo_path: None }
                                │
                                │ provider.open(repo_path)
                                ├──────────────────────────> impl VcsProvider::open()
                                │<─────────────────────────── Ok(())
                                │
                                │ provider.stage(&files)
                                ├──────────────────────────> impl VcsProvider::stage()
                                │                              │
                                │                              │ git2::Repository::open()
                                │                              │ repo.index()
                                │                              │ For each path:
                                │                              │   index.add_path(path)
                                │                              │ index.write()
                                │<─────────────────────────── Ok(())
                                │
                                │ Return
                                ├──────────────────────────> Ok(())
```

**Key Files:**
- `/home/adentic/swe-studio/gui/backend/src/commands/source_control/staging.rs:6-12` - `git_stage()` command
- `/home/adentic/swe-studio/crates/swe-vcs/vcs-spi/src/provider.rs:14` - `VcsProvider::stage()` trait method
- `/home/adentic/swe-studio/crates/swe-vcs/vcs-core/src/git.rs:84-107` - `Git2Provider::stage()` implementation

**Flow:**
1. Backend creates provider and opens repository
2. Calls stage() with file path array
3. Git2Provider gets git index
4. Adds each path to index using git2::Index::add_path()
5. Writes index to disk
6. Returns success/error

### git_unstage Sequence

```
Frontend                    Backend                         Core
────────                    ───────                         ────
                            gui/backend/src/                crates/swe-vcs/
                            commands/source_control/
                            staging.rs

                            git_unstage(repo_path, files)
                                │
                                │ Git2Provider::new()
                                ├──────────────────────────> Git2Provider { repo_path: None }
                                │
                                │ provider.open(repo_path)
                                ├──────────────────────────> impl VcsProvider::open()
                                │<─────────────────────────── Ok(())
                                │
                                │ provider.unstage(&files)
                                ├──────────────────────────> impl VcsProvider::unstage()
                                │<─────────────────────────── Ok() (stub - no-op)
                                │
                                │ Return
                                ├──────────────────────────> Ok(())
```

**Key Files:**
- `/home/adentic/swe-studio/gui/backend/src/commands/source_control/staging.rs:15-21` - `git_unstage()` command
- `/home/adentic/swe-studio/crates/swe-vcs/vcs-core/src/git.rs:109-112` - `Git2Provider::unstage()` stub

**Note:** Currently a stub - would call `git reset HEAD <files>` when implemented.

## Architecture Layers

### Layer Responsibilities

**vcs-common (L1):**
- `VcsStatus`: { branch, files, ahead, behind }
- `FileStatusEntry`: { path, status, staged }
- `FileStatus`: enum (Untracked, Modified, Deleted, Added, etc.)
- `VcsError`: error types

**vcs-spi (L2):**
- `VcsProvider` trait: Defines sync interface for VCS operations
  - `open(&mut self, path: &str)`
  - `status(&self) -> Result<VcsStatus>`
  - `stage(&self, paths: &[String])`
  - `unstage(&self, paths: &[String])`
  - `commit(&self, message: &str)`
  - `log(&self, limit: usize)`
  - `diff(&self, path: Option<&str>)`

**vcs-core (L4):**
- `Git2Provider`: Implements VcsProvider using git2 library
- Manages repository state (repo_path)
- Maps git2 types to vcs-common types

**Backend Commands:**
- Create provider per-request (stateless commands)
- Transform core types to backend-specific types (GitStatus)
- Handle Tauri command async/await

### Data Flow Pattern

All VCS operations follow this pattern:

1. **Backend**: Create Git2Provider, open repo
2. **Backend**: Call VcsProvider method
3. **Core**: Use git2 library to perform operation
4. **Core**: Map git2 types to vcs-common types
5. **Backend**: Transform to command-specific response types
6. **Backend**: Return to frontend

This ensures:
- Core is UI-agnostic (can be used by CLI, TUI, GUI)
- Provider trait allows alternative implementations (Jujutsu, Mercurial)
- Backend handles presentation concerns
