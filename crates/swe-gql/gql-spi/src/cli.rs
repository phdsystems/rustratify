//! Git CLI backend trait for complex operations

use async_trait::async_trait;
use gql_common::{Result, StashRow};

/// CLI backend for operations not supported by git2
#[async_trait]
pub trait GitCliBackend: Send + Sync {
    /// Rebase a branch onto another
    async fn rebase(&self, branch: &str, onto: &str, interactive: bool) -> Result<()>;

    /// Abort an in-progress rebase
    async fn rebase_abort(&self) -> Result<()>;

    /// Continue a rebase after resolving conflicts
    async fn rebase_continue(&self) -> Result<()>;

    /// Push changes to stash
    async fn stash_push(&self, message: Option<&str>, include_untracked: bool) -> Result<String>;

    /// Pop the top stash entry
    async fn stash_pop(&self, index: Option<usize>) -> Result<()>;

    /// Apply a stash entry without removing it
    async fn stash_apply(&self, index: Option<usize>) -> Result<()>;

    /// Drop a stash entry
    async fn stash_drop(&self, index: Option<usize>) -> Result<()>;

    /// List all stash entries
    async fn stash_list(&self) -> Result<Vec<StashRow>>;

    /// Cherry-pick commits
    async fn cherry_pick(&self, commits: &[String]) -> Result<()>;

    /// Abort an in-progress cherry-pick
    async fn cherry_pick_abort(&self) -> Result<()>;

    /// Continue a cherry-pick after resolving conflicts
    async fn cherry_pick_continue(&self) -> Result<()>;

    /// Start a bisect
    async fn bisect_start(&self, bad: &str, good: &str) -> Result<()>;

    /// Mark current commit as good in bisect
    async fn bisect_good(&self) -> Result<String>;

    /// Mark current commit as bad in bisect
    async fn bisect_bad(&self) -> Result<String>;

    /// Reset bisect state
    async fn bisect_reset(&self) -> Result<()>;

    /// Run bisect with a test command
    async fn bisect_run(&self, command: &str) -> Result<BisectResult>;

    /// Merge a branch
    async fn merge(&self, branch: &str, no_ff: bool, message: Option<&str>) -> Result<()>;

    /// Abort an in-progress merge
    async fn merge_abort(&self) -> Result<()>;

    /// Fetch from remotes
    async fn fetch(&self, remote: Option<&str>, prune: bool) -> Result<()>;

    /// Push to remote
    async fn push(&self, remote: &str, branch: &str, force: bool) -> Result<()>;

    /// Pull from remote
    async fn pull(&self, remote: Option<&str>, rebase: bool) -> Result<()>;
}

/// Result of a bisect run
#[derive(Debug, Clone)]
pub struct BisectResult {
    /// The first bad commit found
    pub first_bad_commit: String,
    /// Number of steps taken
    pub steps: usize,
    /// Output from the bisect
    pub output: String,
}
