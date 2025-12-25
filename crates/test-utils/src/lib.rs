//! Test Utils - Common testing utilities
//!
//! Provides helpers for testing:
//! - `temp_dir()` - Create temporary directory
//! - `temp_file()` - Create temporary file with content
//! - `temp_project()` - Create project structure (rust, node, python)
//! - `TestRepo` - Git repository wrapper for testing VCS operations
//! - `test_provider!` - Generate standard provider tests
//!
//! # Builder Pattern Macros
//!
//! - `builder_setters!` - Generate setter methods for `Option<String>` fields
//! - `builder_setters_typed!` - Generate setter methods with custom types
//!
//! ## Example
//!
//! ```ignore
//! use test_utils::builder_setters;
//!
//! pub struct MyBuilder {
//!     name: Option<String>,
//!     description: Option<String>,
//! }
//!
//! impl MyBuilder {
//!     builder_setters! {
//!         /// Set the name
//!         name => name,
//!         /// Set the description
//!         description => description,
//!     }
//! }
//! ```

use std::path::PathBuf;

pub use tempfile;
pub use git2;

pub mod provider_testing;

/// Create a temporary directory for tests
pub fn temp_dir() -> tempfile::TempDir {
    tempfile::tempdir().expect("Failed to create temp directory")
}

/// Create a temporary file with content
pub fn temp_file(content: &str) -> (tempfile::NamedTempFile, PathBuf) {
    use std::io::Write;

    let mut file = tempfile::NamedTempFile::new().expect("Failed to create temp file");
    file.write_all(content.as_bytes()).expect("Failed to write to temp file");
    let path = file.path().to_path_buf();
    (file, path)
}

/// Create a temporary project structure
pub fn temp_project(project_type: &str) -> tempfile::TempDir {
    let dir = temp_dir();
    let path = dir.path();

    match project_type {
        "rust" => {
            std::fs::write(
                path.join("Cargo.toml"),
                r#"[package]
name = "test-project"
version = "0.1.0"
edition = "2021"
"#,
            ).expect("Failed to write Cargo.toml");

            std::fs::create_dir_all(path.join("src")).expect("Failed to create src dir");
            std::fs::write(path.join("src/lib.rs"), "// test").expect("Failed to write lib.rs");
        }
        "node" => {
            std::fs::write(
                path.join("package.json"),
                r#"{"name": "test-project", "version": "1.0.0"}"#,
            ).expect("Failed to write package.json");
        }
        "python" => {
            std::fs::write(
                path.join("pyproject.toml"),
                r#"[project]
name = "test-project"
version = "0.1.0"
"#,
            ).expect("Failed to write pyproject.toml");
        }
        _ => {}
    }

    dir
}

/// Assert that a file exists
pub fn assert_file_exists(path: &std::path::Path) {
    assert!(path.exists(), "File does not exist: {:?}", path);
}

/// Assert that a file contains text
pub fn assert_file_contains(path: &std::path::Path, text: &str) {
    let content = std::fs::read_to_string(path).expect("Failed to read file");
    assert!(content.contains(text), "File {:?} does not contain: {}", path, text);
}

/// A test repository with git initialized
///
/// Wraps git repository creation for testing VCS operations.
///
/// # Example
///
/// ```no_run
/// use test_utils::TestRepo;
///
/// let repo = TestRepo::new();
/// repo.write_file("README.md", "# Test");
/// repo.commit_all("Initial commit");
/// ```
pub struct TestRepo {
    /// Temporary directory containing the repo
    pub dir: tempfile::TempDir,
    /// Path to the repository
    pub path: PathBuf,
    /// Git repository handle
    repo: git2::Repository,
}

impl TestRepo {
    /// Create a new git repository in a temporary directory
    pub fn new() -> Self {
        let dir = temp_dir();
        let path = dir.path().to_path_buf();

        // Initialize git repo
        let repo = git2::Repository::init(&path).expect("Failed to init git repo");

        // Configure user for commits
        {
            let mut config = repo.config().expect("Failed to get config");
            config.set_str("user.name", "Test User").expect("Failed to set user.name");
            config.set_str("user.email", "test@example.com").expect("Failed to set user.email");
        }

        Self { dir, path, repo }
    }

    /// Create a new git repository with a project structure
    pub fn with_project(project_type: &str) -> Self {
        let test_repo = Self::new();

        match project_type {
            "rust" => {
                test_repo.write_file("Cargo.toml", r#"[package]
name = "test-project"
version = "0.1.0"
edition = "2021"
"#);
                std::fs::create_dir_all(test_repo.path.join("src"))
                    .expect("Failed to create src dir");
                test_repo.write_file("src/lib.rs", "// test lib");
            }
            "node" => {
                test_repo.write_file("package.json", r#"{"name": "test-project", "version": "1.0.0"}"#);
            }
            "python" => {
                test_repo.write_file("pyproject.toml", r#"[project]
name = "test-project"
version = "0.1.0"
"#);
            }
            _ => {}
        }

        test_repo
    }

    /// Write a file to the repository
    pub fn write_file(&self, relative_path: &str, content: &str) {
        let full_path = self.path.join(relative_path);
        if let Some(parent) = full_path.parent() {
            std::fs::create_dir_all(parent).expect("Failed to create parent dir");
        }
        std::fs::write(&full_path, content).expect("Failed to write file");
    }

    /// Read a file from the repository
    pub fn read_file(&self, relative_path: &str) -> String {
        let full_path = self.path.join(relative_path);
        std::fs::read_to_string(&full_path).expect("Failed to read file")
    }

    /// Stage a file
    pub fn stage(&self, relative_path: &str) {
        let mut index = self.repo.index().expect("Failed to get index");
        index.add_path(std::path::Path::new(relative_path))
            .expect("Failed to add path to index");
        index.write().expect("Failed to write index");
    }

    /// Stage all files
    pub fn stage_all(&self) {
        let mut index = self.repo.index().expect("Failed to get index");
        index.add_all(["*"].iter(), git2::IndexAddOption::DEFAULT, None)
            .expect("Failed to add all");
        index.write().expect("Failed to write index");
    }

    /// Commit staged changes
    pub fn commit(&self, message: &str) -> git2::Oid {
        let mut index = self.repo.index().expect("Failed to get index");
        let tree_id = index.write_tree().expect("Failed to write tree");
        let tree = self.repo.find_tree(tree_id).expect("Failed to find tree");

        let sig = self.repo.signature().expect("Failed to get signature");

        let parent_commit = self.repo.head().ok()
            .and_then(|head| head.peel_to_commit().ok());

        let parents: Vec<&git2::Commit> = parent_commit.iter().collect();

        self.repo.commit(
            Some("HEAD"),
            &sig,
            &sig,
            message,
            &tree,
            &parents,
        ).expect("Failed to commit")
    }

    /// Stage all and commit
    pub fn commit_all(&self, message: &str) -> git2::Oid {
        self.stage_all();
        self.commit(message)
    }

    /// Add and commit a specific file
    pub fn commit_file(&self, relative_path: &str, content: &str, message: &str) -> git2::Oid {
        self.write_file(relative_path, content);
        self.stage(relative_path);
        self.commit(message)
    }

    /// Get the current branch name
    pub fn current_branch(&self) -> String {
        self.repo.head()
            .ok()
            .and_then(|head| head.shorthand().map(String::from))
            .unwrap_or_else(|| "HEAD".to_string())
    }

    /// Check if a file is untracked
    pub fn is_untracked(&self, relative_path: &str) -> bool {
        let statuses = self.repo.statuses(None).expect("Failed to get statuses");
        statuses.iter().any(|entry| {
            entry.path() == Some(relative_path) &&
            entry.status().contains(git2::Status::WT_NEW)
        })
    }

    /// Check if a file is modified
    pub fn is_modified(&self, relative_path: &str) -> bool {
        let statuses = self.repo.statuses(None).expect("Failed to get statuses");
        statuses.iter().any(|entry| {
            entry.path() == Some(relative_path) &&
            entry.status().contains(git2::Status::WT_MODIFIED)
        })
    }

    /// Get number of commits
    pub fn commit_count(&self) -> usize {
        let mut count = 0;
        if let Ok(head) = self.repo.head() {
            if let Ok(commit) = head.peel_to_commit() {
                let mut revwalk = self.repo.revwalk().expect("Failed to create revwalk");
                revwalk.push(commit.id()).expect("Failed to push commit");
                count = revwalk.count();
            }
        }
        count
    }
}

impl Default for TestRepo {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_repo_new() {
        let repo = TestRepo::new();
        assert!(repo.path.exists());
        assert!(repo.path.join(".git").exists());
    }

    #[test]
    fn test_repo_with_project() {
        let repo = TestRepo::with_project("rust");
        assert!(repo.path.join("Cargo.toml").exists());
        assert!(repo.path.join("src/lib.rs").exists());
    }

    #[test]
    fn test_repo_commit() {
        let repo = TestRepo::new();
        repo.commit_file("README.md", "# Test", "Initial commit");
        assert_eq!(repo.commit_count(), 1);
    }

    #[test]
    fn test_repo_untracked() {
        let repo = TestRepo::new();
        repo.write_file("new.txt", "content");
        assert!(repo.is_untracked("new.txt"));
    }

    #[test]
    fn test_repo_modified() {
        let repo = TestRepo::new();
        repo.commit_file("test.txt", "original", "Initial");
        repo.write_file("test.txt", "modified");
        assert!(repo.is_modified("test.txt"));
    }
}
