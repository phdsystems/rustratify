//! Git backend traits

use async_trait::async_trait;
use ql_api::Result;
use std::path::Path;

/// Git backend for native operations (via git2)
#[async_trait]
pub trait GitBackend: Send + Sync {
    /// Open a repository
    fn open(&mut self, path: &Path) -> Result<()>;

    /// Query commits
    async fn query_commits(
        &self,
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> Result<Vec<CommitData>>;

    /// Query branches
    async fn query_branches(&self) -> Result<Vec<BranchData>>;

    /// Query tags
    async fn query_tags(&self) -> Result<Vec<TagData>>;

    /// Query status
    async fn query_status(&self) -> Result<Vec<StatusData>>;

    /// Query remotes
    async fn query_remotes(&self) -> Result<Vec<RemoteData>>;

    /// Create a commit
    async fn create_commit(&self, message: &str, files: &[String]) -> Result<String>;

    /// Checkout branch or commit
    async fn checkout(&self, target: &str) -> Result<()>;
}

/// Git CLI backend for complex operations
#[async_trait]
pub trait GitCliBackend: Send + Sync {
    /// Rebase branch onto target
    async fn rebase(&self, branch: &str, onto: &str) -> Result<()>;

    /// Merge branch
    async fn merge(&self, branch: &str) -> Result<()>;

    /// Cherry-pick commits
    async fn cherry_pick(&self, commits: &[String]) -> Result<()>;

    /// Push to remote
    async fn push(&self, remote: &str, branch: &str, force: bool) -> Result<()>;

    /// Pull from remote
    async fn pull(&self, remote: Option<&str>, rebase: bool) -> Result<()>;

    /// Fetch from remote
    async fn fetch(&self, remote: Option<&str>, prune: bool) -> Result<()>;

    /// Stash push
    async fn stash_push(&self, message: Option<&str>) -> Result<()>;

    /// Stash pop
    async fn stash_pop(&self, index: Option<usize>) -> Result<()>;

    /// Stash list
    async fn stash_list(&self) -> Result<Vec<StashData>>;
}

// Data types returned by backends

#[derive(Debug, Clone)]
pub struct CommitData {
    pub id: String,
    pub message: String,
    pub author: String,
    pub email: String,
    pub date: String,
    pub parents: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct BranchData {
    pub name: String,
    pub is_head: bool,
    pub is_remote: bool,
    pub upstream: Option<String>,
    pub ahead: usize,
    pub behind: usize,
}

#[derive(Debug, Clone)]
pub struct TagData {
    pub name: String,
    pub commit: String,
    pub message: Option<String>,
    pub tagger: Option<String>,
    pub date: Option<String>,
}

#[derive(Debug, Clone)]
pub struct StatusData {
    pub path: String,
    pub status: String,
    pub staged: bool,
}

#[derive(Debug, Clone)]
pub struct RemoteData {
    pub name: String,
    pub url: String,
    pub push_url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct StashData {
    pub index: usize,
    pub message: String,
    pub branch: String,
    pub commit: String,
}
