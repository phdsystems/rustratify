//! Consumer-facing service traits

use async_trait::async_trait;
use vcs_spi::{Commit, FileDiff, VcsError, VcsStatus};

/// Version control service trait
///
/// Provides async API for version control operations.
/// This is the main API that clients should use.
#[async_trait]
pub trait VcsService: Send + Sync {
    /// Open a repository at the given path
    async fn open(&mut self, path: &str) -> Result<(), VcsError>;

    /// Get the current repository status
    async fn status(&self) -> Result<VcsStatus, VcsError>;

    /// Stage files for commit
    async fn stage(&self, paths: &[String]) -> Result<(), VcsError>;

    /// Unstage files
    async fn unstage(&self, paths: &[String]) -> Result<(), VcsError>;

    /// Create a commit with the given message
    async fn commit(&self, message: &str) -> Result<Commit, VcsError>;

    /// Get commit log with a limit on number of commits
    async fn log(&self, limit: usize) -> Result<Vec<Commit>, VcsError>;

    /// Get file diffs
    async fn diff(&self, path: Option<&str>) -> Result<Vec<FileDiff>, VcsError>;

    /// Get the repository description
    async fn get_description(&self) -> Result<Option<String>, VcsError>;

    /// Set the repository description
    async fn set_description(&self, description: &str) -> Result<(), VcsError>;
}
