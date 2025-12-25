//! Provider traits for VCS implementations

use crate::{Commit, FileDiff, VcsError, VcsStatus};

/// Version control provider trait
///
/// Implementations provide VCS-specific capabilities (Git, Mercurial, etc.)
/// This is a synchronous trait for direct VCS operations.
pub trait VcsProvider: Send + Sync {
    /// Open a repository at the given path
    fn open(&mut self, path: &str) -> Result<(), VcsError>;

    /// Get the current repository status
    fn status(&self) -> Result<VcsStatus, VcsError>;

    /// Stage files for commit
    fn stage(&self, paths: &[String]) -> Result<(), VcsError>;

    /// Unstage files
    fn unstage(&self, paths: &[String]) -> Result<(), VcsError>;

    /// Create a commit with the given message
    fn commit(&self, message: &str) -> Result<Commit, VcsError>;

    /// Get commit log with a limit on number of commits
    fn log(&self, limit: usize) -> Result<Vec<Commit>, VcsError>;

    /// Get file diffs
    fn diff(&self, path: Option<&str>) -> Result<Vec<FileDiff>, VcsError>;

    /// Get the repository description
    fn get_description(&self) -> Result<Option<String>, VcsError>;

    /// Set the repository description
    fn set_description(&self, description: &str) -> Result<(), VcsError>;
}
