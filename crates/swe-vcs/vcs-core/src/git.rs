//! Git provider implementation using git2

use std::path::PathBuf;
use vcs_spi::{Commit, FileDiff, FileStatus, FileStatusEntry, VcsError, VcsProvider, VcsStatus};

/// Git provider implementation using git2
pub struct Git2Provider {
    repo_path: Option<PathBuf>,
}

impl Git2Provider {
    pub fn new() -> Self {
        Self { repo_path: None }
    }
}

impl Default for Git2Provider {
    fn default() -> Self {
        Self::new()
    }
}

impl VcsProvider for Git2Provider {
    fn open(&mut self, path: &str) -> Result<(), VcsError> {
        let path_buf = PathBuf::from(path);
        if path_buf.join(".git").exists() {
            self.repo_path = Some(path_buf);
            Ok(())
        } else {
            Err(VcsError::NotARepository)
        }
    }

    fn status(&self) -> Result<VcsStatus, VcsError> {
        let repo_path = self.repo_path.as_ref().ok_or(VcsError::NoRepositoryOpened)?;

        let repo = git2::Repository::open(repo_path)
            .map_err(|e| VcsError::FailedToOpen(e.to_string()))?;

        let head = repo.head().ok();
        let branch = head
            .and_then(|h| h.shorthand().map(|s| s.to_string()))
            .unwrap_or_else(|| "HEAD".to_string());

        let mut files = Vec::new();
        if let Ok(statuses) = repo.statuses(None) {
            for entry in statuses.iter() {
                let status = entry.status();
                let file_status = if status.is_wt_new() {
                    FileStatus::Untracked
                } else if status.is_wt_modified() || status.is_index_modified() {
                    FileStatus::Modified
                } else if status.is_wt_deleted() || status.is_index_deleted() {
                    FileStatus::Deleted
                } else if status.is_index_new() {
                    FileStatus::Added
                } else if status.is_ignored() {
                    FileStatus::Ignored
                } else if status.is_conflicted() {
                    FileStatus::Conflicted
                } else {
                    FileStatus::Unchanged
                };

                if file_status != FileStatus::Unchanged && file_status != FileStatus::Ignored {
                    files.push(FileStatusEntry {
                        path: entry.path().unwrap_or("").to_string(),
                        status: file_status,
                        staged: status.is_index_new()
                            || status.is_index_modified()
                            || status.is_index_deleted(),
                    });
                }
            }
        }

        Ok(VcsStatus {
            branch,
            files,
            ahead: 0,
            behind: 0,
        })
    }

    fn stage(&self, paths: &[String]) -> Result<(), VcsError> {
        let repo_path = self.repo_path.as_ref().ok_or(VcsError::NoRepositoryOpened)?;
        let repo = git2::Repository::open(repo_path)
            .map_err(|e| VcsError::FailedToOpen(e.to_string()))?;

        let mut index = repo
            .index()
            .map_err(|e| VcsError::FailedToGetIndex(e.to_string()))?;

        for path in paths {
            index.add_path(std::path::Path::new(path)).map_err(|e| {
                VcsError::FailedToStage {
                    path: path.clone(),
                    error: e.to_string(),
                }
            })?;
        }

        index
            .write()
            .map_err(|e| VcsError::FailedToWriteIndex(e.to_string()))?;

        Ok(())
    }

    fn unstage(&self, _paths: &[String]) -> Result<(), VcsError> {
        // Stub - would use git reset HEAD
        Ok(())
    }

    fn commit(&self, message: &str) -> Result<Commit, VcsError> {
        let repo_path = self.repo_path.as_ref().ok_or(VcsError::NoRepositoryOpened)?;
        let repo = git2::Repository::open(repo_path)
            .map_err(|e| VcsError::FailedToOpen(e.to_string()))?;

        let sig = repo
            .signature()
            .map_err(|e| VcsError::FailedToGetSignature(e.to_string()))?;

        let mut index = repo
            .index()
            .map_err(|e| VcsError::FailedToGetIndex(e.to_string()))?;

        let tree_id = index
            .write_tree()
            .map_err(|e| VcsError::FailedToWriteTree(e.to_string()))?;

        let tree = repo
            .find_tree(tree_id)
            .map_err(|e| VcsError::FailedToFindTree(e.to_string()))?;

        let parent = repo.head().ok().and_then(|h| h.peel_to_commit().ok());

        let parents: Vec<&git2::Commit> = parent.iter().collect();

        let oid = repo
            .commit(Some("HEAD"), &sig, &sig, message, &tree, &parents)
            .map_err(|e| VcsError::FailedToCommit(e.to_string()))?;

        Ok(Commit {
            id: oid.to_string(),
            message: message.to_string(),
            author: sig.name().unwrap_or("Unknown").to_string(),
            email: sig.email().unwrap_or("").to_string(),
            timestamp: sig.when().seconds(),
            parents: parents.iter().map(|p| p.id().to_string()).collect(),
        })
    }

    fn log(&self, limit: usize) -> Result<Vec<Commit>, VcsError> {
        let repo_path = self.repo_path.as_ref().ok_or(VcsError::NoRepositoryOpened)?;
        let repo = git2::Repository::open(repo_path)
            .map_err(|e| VcsError::FailedToOpen(e.to_string()))?;

        let mut revwalk = repo
            .revwalk()
            .map_err(|e| VcsError::FailedToCreateRevwalk(e.to_string()))?;

        revwalk
            .push_head()
            .map_err(|e| VcsError::FailedToPushHead(e.to_string()))?;

        let mut commits = Vec::new();
        for oid in revwalk.take(limit).filter_map(Result::ok) {
            if let Ok(commit) = repo.find_commit(oid) {
                commits.push(Commit {
                    id: commit.id().to_string(),
                    message: commit.message().unwrap_or("").to_string(),
                    author: commit.author().name().unwrap_or("Unknown").to_string(),
                    email: commit.author().email().unwrap_or("").to_string(),
                    timestamp: commit.time().seconds(),
                    parents: commit.parents().map(|p| p.id().to_string()).collect(),
                });
            }
        }

        Ok(commits)
    }

    fn diff(&self, _path: Option<&str>) -> Result<Vec<FileDiff>, VcsError> {
        // Stub implementation
        Ok(Vec::new())
    }

    fn get_description(&self) -> Result<Option<String>, VcsError> {
        let repo_path = self.repo_path.as_ref().ok_or(VcsError::NoRepositoryOpened)?;
        let description_path = repo_path.join(".git").join("description");

        if !description_path.exists() {
            return Ok(None);
        }

        let content = std::fs::read_to_string(&description_path)?;
        let trimmed = content.trim();

        // Git's default description is "Unnamed repository; edit this file..."
        // Return None if it's the default placeholder
        if trimmed.starts_with("Unnamed repository") {
            return Ok(None);
        }

        if trimmed.is_empty() {
            Ok(None)
        } else {
            Ok(Some(trimmed.to_string()))
        }
    }

    fn set_description(&self, description: &str) -> Result<(), VcsError> {
        let repo_path = self.repo_path.as_ref().ok_or(VcsError::NoRepositoryOpened)?;
        let description_path = repo_path.join(".git").join("description");

        std::fs::write(&description_path, description)?;
        Ok(())
    }
}
