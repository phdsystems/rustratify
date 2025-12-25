//! Git backend provider trait

use async_trait::async_trait;
use gql_common::{
    BlameRow, BranchRow, CommitRow, DiffRow, FileRow, GqlError, RemoteRow, Result, StashRow,
    StatusRow, TagRow,
};
use std::path::Path;

use crate::filter::*;

/// Main Git backend provider trait for git2-based operations
///
/// Note: This trait does not require Send + Sync because git2::Repository
/// is not thread-safe. For async usage, wrap in a Mutex or use spawn_blocking.
#[async_trait(?Send)]
pub trait GitBackend {
    /// Open a repository at the given path
    fn open(&mut self, path: &Path) -> Result<()>;

    /// Close the repository
    fn close(&mut self);

    /// Check if a repository is open
    fn is_open(&self) -> bool;

    /// Get the repository path
    fn repo_path(&self) -> Option<&Path>;

    // ========================================
    // Read operations
    // ========================================

    /// Query commits with optional filter
    async fn query_commits(&self, filter: &CommitFilter) -> Result<Vec<CommitRow>>;

    /// Query branches with optional filter
    async fn query_branches(&self, filter: &BranchFilter) -> Result<Vec<BranchRow>>;

    /// Query tags with optional filter
    async fn query_tags(&self, filter: &TagFilter) -> Result<Vec<TagRow>>;

    /// Query diff for a commit or working tree
    async fn query_diff(&self, filter: &DiffFilter) -> Result<Vec<DiffRow>>;

    /// Query blame for a file
    async fn query_blame(&self, filter: &BlameFilter) -> Result<Vec<BlameRow>>;

    /// Query working tree status
    async fn query_status(&self) -> Result<Vec<StatusRow>>;

    /// Query remotes
    async fn query_remotes(&self) -> Result<Vec<RemoteRow>>;

    /// Query stashes
    async fn query_stashes(&self) -> Result<Vec<StashRow>>;

    /// Query files in a tree
    async fn query_files(&self, filter: &FileFilter) -> Result<Vec<FileRow>>;

    // ========================================
    // Write operations
    // ========================================

    /// Create a commit with the given message and staged files
    async fn create_commit(&self, message: &str, files: &[String]) -> Result<CommitRow>;

    /// Create a new branch
    async fn create_branch(&self, name: &str, start_point: Option<&str>) -> Result<BranchRow>;

    /// Delete a branch
    async fn delete_branch(&self, name: &str, force: bool) -> Result<()>;

    /// Update branch settings
    async fn update_branch(&self, name: &str, updates: &BranchUpdates) -> Result<()>;

    /// Create a tag
    async fn create_tag(
        &self,
        name: &str,
        target: &str,
        message: Option<&str>,
    ) -> Result<TagRow>;

    /// Delete a tag
    async fn delete_tag(&self, name: &str) -> Result<()>;

    /// Stage files
    async fn stage_files(&self, files: &[String]) -> Result<()>;

    /// Unstage files
    async fn unstage_files(&self, files: &[String]) -> Result<()>;

    /// Checkout a branch or commit
    async fn checkout(&self, target: &str, create: bool) -> Result<()>;

    /// Reset to a commit
    async fn reset(&self, target: &str, hard: bool) -> Result<()>;

    // ========================================
    // Capability check
    // ========================================

    /// Check if an operation is supported by this backend
    fn supports_operation(&self, op: &str) -> bool;
}

/// Updates for a branch
#[derive(Debug, Clone, Default)]
pub struct BranchUpdates {
    pub upstream: Option<String>,
    pub description: Option<String>,
}

impl BranchUpdates {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_upstream(mut self, upstream: impl Into<String>) -> Self {
        self.upstream = Some(upstream.into());
        self
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}
