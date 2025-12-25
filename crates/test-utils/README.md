# test-utils

Common testing utilities for SWE Studio workspace crates.

## Purpose

Provides reusable helpers for writing tests across the workspace, reducing boilerplate and ensuring consistent test patterns.

## Features

### Temporary Files & Directories

```rust
use test_utils::{temp_dir, temp_file, temp_project};

// Create temporary directory
let dir = temp_dir();

// Create temporary file with content
let (file, path) = temp_file("content");

// Create project structure (rust, node, python)
let project = temp_project("rust");
assert!(project.path().join("Cargo.toml").exists());
```

### TestRepo - Git Repository Helper

`TestRepo` wraps git2 to simplify VCS testing:

```rust
use test_utils::TestRepo;

#[test]
fn test_git_workflow() {
    // Create repo with Rust project
    let repo = TestRepo::with_project("rust");

    // Modify a file
    repo.write_file("src/lib.rs", "// updated");

    // Check status
    assert!(repo.is_modified("src/lib.rs"));

    // Commit
    repo.commit_all("Update lib");
    assert_eq!(repo.commit_count(), 1);
}
```

#### TestRepo Methods

| Method | Description |
|--------|-------------|
| `new()` | Create empty git repo |
| `with_project(type)` | Create repo with project structure (rust/node/python) |
| `write_file(path, content)` | Write file to repo |
| `read_file(path)` | Read file from repo |
| `stage(path)` | Stage a file |
| `stage_all()` | Stage all files |
| `commit(msg)` | Commit staged changes |
| `commit_all(msg)` | Stage all and commit |
| `commit_file(path, content, msg)` | Write, stage, and commit a file |
| `is_untracked(path)` | Check if file is untracked |
| `is_modified(path)` | Check if file is modified |
| `commit_count()` | Get number of commits |
| `current_branch()` | Get current branch name |

### Assertions

```rust
use test_utils::{assert_file_exists, assert_file_contains};

assert_file_exists(&path);
assert_file_contains(&path, "expected text");
```

## E2E Workflow Tests

The crate includes E2E workflow tests that verify cross-crate integration:

```bash
cargo test -p test-utils --test workflow_e2e
```

Tests cover:
- Project + VCS integration (4 tests)
- Editor + VCS workflows (3 tests)
- Full development workflows (5 tests)
- Git description feature (2 tests)

## Usage

Add to your crate's `Cargo.toml`:

```toml
[dev-dependencies]
test-utils = { path = "../test-utils" }
```

## Dependencies

- `tempfile` - Temporary file/directory creation
- `git2` - Git repository operations
- `tokio` - Async runtime for async tests
