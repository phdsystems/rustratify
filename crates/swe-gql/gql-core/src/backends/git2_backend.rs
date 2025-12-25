//! git2-based backend implementation

use async_trait::async_trait;
use git2::Repository;
use gql_common::{
    BlameRow, BranchRow, CommitRow, DiffRow, FileRow, GqlError, RemoteRow, Result, StashRow,
    StatusRow, TagRow,
};
use gql_spi::{
    BlameFilter, BranchFilter, BranchUpdates, CommitFilter, DiffFilter, FileFilter, GitBackend,
    TagFilter,
};
use std::path::{Path, PathBuf};

/// git2-based Git backend
pub struct Git2Backend {
    repo: Option<Repository>,
    repo_path: Option<PathBuf>,
}

impl Git2Backend {
    /// Create a new git2 backend
    pub fn new() -> Self {
        Self {
            repo: None,
            repo_path: None,
        }
    }

    /// Open a repository
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let repo = Repository::open(path).map_err(|e| GqlError::git(e.to_string()))?;
        Ok(Self {
            repo: Some(repo),
            repo_path: Some(path.to_path_buf()),
        })
    }

    fn repo(&self) -> Result<&Repository> {
        self.repo
            .as_ref()
            .ok_or_else(|| GqlError::RepositoryNotFound("No repository opened".to_string()))
    }
}

impl Default for Git2Backend {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait(?Send)]
impl GitBackend for Git2Backend {
    fn open(&mut self, path: &Path) -> Result<()> {
        let repo = Repository::open(path).map_err(|e| GqlError::git(e.to_string()))?;
        self.repo = Some(repo);
        self.repo_path = Some(path.to_path_buf());
        Ok(())
    }

    fn close(&mut self) {
        self.repo = None;
        self.repo_path = None;
    }

    fn is_open(&self) -> bool {
        self.repo.is_some()
    }

    fn repo_path(&self) -> Option<&Path> {
        self.repo_path.as_deref()
    }

    async fn query_commits(&self, filter: &CommitFilter) -> Result<Vec<CommitRow>> {
        let repo = self.repo()?;
        let mut revwalk = repo.revwalk().map_err(|e| GqlError::git(e.to_string()))?;

        // Start from HEAD or specified commit
        if let Some(ref from) = filter.from {
            let oid = repo
                .revparse_single(from)
                .map_err(|e| GqlError::InvalidCommitRef(e.to_string()))?
                .id();
            revwalk.push(oid).map_err(|e| GqlError::git(e.to_string()))?;
        } else {
            revwalk.push_head().map_err(|e| GqlError::git(e.to_string()))?;
        }

        let mut commits = Vec::new();
        let mut count = 0;
        let offset = filter.offset.unwrap_or(0);
        let limit = filter.limit.unwrap_or(usize::MAX);

        for oid in revwalk {
            let oid = oid.map_err(|e| GqlError::git(e.to_string()))?;
            let commit = repo.find_commit(oid).map_err(|e| GqlError::git(e.to_string()))?;

            // Apply filters
            if let Some(ref author) = filter.author {
                let commit_author = commit.author();
                let name = commit_author.name().unwrap_or("");
                let email = commit_author.email().unwrap_or("");
                if !name.contains(author) && !email.contains(author) {
                    continue;
                }
            }

            if let Some(ref message_contains) = filter.message_contains {
                let message = commit.message().unwrap_or("");
                if !message.contains(message_contains) {
                    continue;
                }
            }

            // Handle offset
            if count < offset {
                count += 1;
                continue;
            }

            // Build commit row
            let author = commit.author();
            let committer = commit.committer();
            let parents: Vec<String> = commit.parent_ids().map(|id| id.to_string()).collect();

            commits.push(CommitRow {
                id: oid.to_string(),
                short_id: oid.to_string()[..7].to_string(),
                message: commit.message().unwrap_or("").to_string(),
                author: author.name().unwrap_or("").to_string(),
                author_email: author.email().unwrap_or("").to_string(),
                date: chrono::DateTime::from_timestamp(author.when().seconds(), 0)
                    .unwrap_or_default(),
                committer: committer.name().unwrap_or("").to_string(),
                committer_email: committer.email().unwrap_or("").to_string(),
                committer_date: chrono::DateTime::from_timestamp(committer.when().seconds(), 0)
                    .unwrap_or_default(),
                parents,
            });

            count += 1;
            if commits.len() >= limit {
                break;
            }
        }

        Ok(commits)
    }

    async fn query_branches(&self, filter: &BranchFilter) -> Result<Vec<BranchRow>> {
        let repo = self.repo()?;
        let mut branches = Vec::new();

        let branch_type = if filter.remote.is_some() {
            Some(git2::BranchType::Remote)
        } else {
            None
        };

        for branch in repo.branches(branch_type).map_err(|e| GqlError::git(e.to_string()))? {
            let (branch, branch_type) = branch.map_err(|e| GqlError::git(e.to_string()))?;

            let name = branch.name().map_err(|e| GqlError::git(e.to_string()))?;
            let name = name.unwrap_or("").to_string();

            // Apply name filter
            if let Some(ref pattern) = filter.name_pattern {
                if !name.contains(pattern) {
                    continue;
                }
            }

            let is_head = branch.is_head();
            let commit = branch
                .get()
                .peel_to_commit()
                .map(|c| c.id().to_string())
                .unwrap_or_default();

            let (remote, tracking) = if branch_type == git2::BranchType::Remote {
                let parts: Vec<&str> = name.splitn(2, '/').collect();
                if parts.len() == 2 {
                    (Some(parts[0].to_string()), Some(parts[1].to_string()))
                } else {
                    (None, None)
                }
            } else {
                (None, branch.upstream().ok().and_then(|u| {
                    u.name().ok().flatten().map(|s| s.to_string())
                }))
            };

            branches.push(BranchRow {
                name,
                remote,
                tracking,
                ahead: 0,  // TODO: Calculate ahead/behind
                behind: 0,
                is_head,
                commit,
            });
        }

        Ok(branches)
    }

    async fn query_tags(&self, _filter: &TagFilter) -> Result<Vec<TagRow>> {
        let repo = self.repo()?;
        let mut tags = Vec::new();

        repo.tag_foreach(|oid, name| {
            let name = String::from_utf8_lossy(name).trim_start_matches("refs/tags/").to_string();

            // Try to get tag object for annotated tags
            let (message, tagger, tagger_email, date, is_annotated) =
                if let Ok(tag) = repo.find_tag(oid) {
                    let tagger_sig = tag.tagger();
                    (
                        tag.message().map(|s| s.to_string()),
                        tagger_sig.as_ref().and_then(|t| t.name().map(|s| s.to_string())),
                        tagger_sig.as_ref().and_then(|t| t.email().map(|s| s.to_string())),
                        tagger_sig.and_then(|t| {
                            chrono::DateTime::from_timestamp(t.when().seconds(), 0)
                        }),
                        true,
                    )
                } else {
                    (None, None, None, None, false)
                };

            tags.push(TagRow {
                name,
                commit: oid.to_string(),
                message,
                tagger,
                tagger_email,
                date,
                is_annotated,
            });
            true
        })
        .map_err(|e| GqlError::git(e.to_string()))?;

        Ok(tags)
    }

    async fn query_diff(&self, _filter: &DiffFilter) -> Result<Vec<DiffRow>> {
        // TODO: Implement diff queries
        Ok(vec![])
    }

    async fn query_blame(&self, _filter: &BlameFilter) -> Result<Vec<BlameRow>> {
        // TODO: Implement blame queries
        Ok(vec![])
    }

    async fn query_status(&self) -> Result<Vec<StatusRow>> {
        let repo = self.repo()?;
        let statuses = repo
            .statuses(None)
            .map_err(|e| GqlError::git(e.to_string()))?;

        let mut rows = Vec::new();
        for entry in statuses.iter() {
            let status = entry.status();
            let file = entry.path().unwrap_or("").to_string();

            let file_status = if status.is_wt_new() || status.is_index_new() {
                gql_common::FileStatus::New
            } else if status.is_wt_modified() || status.is_index_modified() {
                gql_common::FileStatus::Modified
            } else if status.is_wt_deleted() || status.is_index_deleted() {
                gql_common::FileStatus::Deleted
            } else if status.is_wt_renamed() || status.is_index_renamed() {
                gql_common::FileStatus::Renamed
            } else if status.is_conflicted() {
                gql_common::FileStatus::Conflicted
            } else if status.is_ignored() {
                gql_common::FileStatus::Ignored
            } else {
                gql_common::FileStatus::Untracked
            };

            let staged = status.is_index_new()
                || status.is_index_modified()
                || status.is_index_deleted()
                || status.is_index_renamed();

            rows.push(StatusRow {
                file,
                status: file_status,
                staged,
            });
        }

        Ok(rows)
    }

    async fn query_remotes(&self) -> Result<Vec<RemoteRow>> {
        let repo = self.repo()?;
        let remotes = repo.remotes().map_err(|e| GqlError::git(e.to_string()))?;

        let mut rows = Vec::new();
        for name in remotes.iter().flatten() {
            if let Ok(remote) = repo.find_remote(name) {
                rows.push(RemoteRow {
                    name: name.to_string(),
                    url: remote.url().unwrap_or("").to_string(),
                    push_url: remote.pushurl().map(|s| s.to_string()),
                });
            }
        }

        Ok(rows)
    }

    async fn query_stashes(&self) -> Result<Vec<StashRow>> {
        // TODO: Implement stash queries
        Ok(vec![])
    }

    async fn query_files(&self, _filter: &FileFilter) -> Result<Vec<FileRow>> {
        // TODO: Implement file tree queries
        Ok(vec![])
    }

    async fn create_commit(&self, _message: &str, _files: &[String]) -> Result<CommitRow> {
        Err(GqlError::execution("create_commit not yet implemented"))
    }

    async fn create_branch(&self, _name: &str, _start_point: Option<&str>) -> Result<BranchRow> {
        Err(GqlError::execution("create_branch not yet implemented"))
    }

    async fn delete_branch(&self, _name: &str, _force: bool) -> Result<()> {
        Err(GqlError::execution("delete_branch not yet implemented"))
    }

    async fn update_branch(&self, _name: &str, _updates: &BranchUpdates) -> Result<()> {
        Err(GqlError::execution("update_branch not yet implemented"))
    }

    async fn create_tag(
        &self,
        _name: &str,
        _target: &str,
        _message: Option<&str>,
    ) -> Result<TagRow> {
        Err(GqlError::execution("create_tag not yet implemented"))
    }

    async fn delete_tag(&self, _name: &str) -> Result<()> {
        Err(GqlError::execution("delete_tag not yet implemented"))
    }

    async fn stage_files(&self, _files: &[String]) -> Result<()> {
        Err(GqlError::execution("stage_files not yet implemented"))
    }

    async fn unstage_files(&self, _files: &[String]) -> Result<()> {
        Err(GqlError::execution("unstage_files not yet implemented"))
    }

    async fn checkout(&self, _target: &str, _create: bool) -> Result<()> {
        Err(GqlError::execution("checkout not yet implemented"))
    }

    async fn reset(&self, _target: &str, _hard: bool) -> Result<()> {
        Err(GqlError::execution("reset not yet implemented"))
    }

    fn supports_operation(&self, op: &str) -> bool {
        matches!(
            op,
            "query_commits"
                | "query_branches"
                | "query_tags"
                | "query_status"
                | "query_remotes"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backend_new() {
        let backend = Git2Backend::new();
        assert!(!backend.is_open());
    }
}
