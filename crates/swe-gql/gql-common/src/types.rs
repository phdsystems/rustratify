//! Git data types for query results

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Commit information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommitRow {
    pub id: String,
    pub short_id: String,
    pub message: String,
    pub author: String,
    pub author_email: String,
    pub date: DateTime<Utc>,
    pub committer: String,
    pub committer_email: String,
    pub committer_date: DateTime<Utc>,
    pub parents: Vec<String>,
}

/// Branch information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BranchRow {
    pub name: String,
    pub remote: Option<String>,
    pub tracking: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub is_head: bool,
    pub commit: String,
}

/// Tag information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TagRow {
    pub name: String,
    pub commit: String,
    pub message: Option<String>,
    pub tagger: Option<String>,
    pub tagger_email: Option<String>,
    pub date: Option<DateTime<Utc>>,
    pub is_annotated: bool,
}

/// Diff file information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiffRow {
    pub file: String,
    pub old_file: Option<String>,
    pub status: DiffStatus,
    pub additions: usize,
    pub deletions: usize,
    pub hunks: Vec<DiffHunk>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DiffStatus {
    Added,
    Modified,
    Deleted,
    Renamed,
    Copied,
    TypeChanged,
    Untracked,
    Ignored,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiffHunk {
    pub old_start: u32,
    pub old_lines: u32,
    pub new_start: u32,
    pub new_lines: u32,
    pub header: String,
    pub lines: Vec<DiffLine>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiffLine {
    pub origin: DiffLineOrigin,
    pub content: String,
    pub old_lineno: Option<u32>,
    pub new_lineno: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DiffLineOrigin {
    Context,
    Addition,
    Deletion,
    Header,
    Binary,
}

/// Blame line information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlameRow {
    pub line: usize,
    pub content: String,
    pub commit: String,
    pub short_commit: String,
    pub author: String,
    pub author_email: String,
    pub date: DateTime<Utc>,
    pub original_line: usize,
    pub original_file: Option<String>,
}

/// File status information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatusRow {
    pub file: String,
    pub status: FileStatus,
    pub staged: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FileStatus {
    New,
    Modified,
    Deleted,
    Renamed,
    Copied,
    Untracked,
    Ignored,
    Conflicted,
}

/// Remote information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemoteRow {
    pub name: String,
    pub url: String,
    pub push_url: Option<String>,
}

/// Stash entry information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StashRow {
    pub index: usize,
    pub message: String,
    pub branch: Option<String>,
    pub commit: String,
    pub date: DateTime<Utc>,
}

/// File tree entry
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileRow {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    pub size: Option<u64>,
    pub mode: u32,
}

/// Generic row type for dynamic results
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Row {
    Commit(CommitRow),
    Branch(BranchRow),
    Tag(TagRow),
    Diff(DiffRow),
    Blame(BlameRow),
    Status(StatusRow),
    Remote(RemoteRow),
    Stash(StashRow),
    File(FileRow),
}

impl Row {
    pub fn as_commit(&self) -> Option<&CommitRow> {
        match self {
            Row::Commit(r) => Some(r),
            _ => None,
        }
    }

    pub fn as_branch(&self) -> Option<&BranchRow> {
        match self {
            Row::Branch(r) => Some(r),
            _ => None,
        }
    }

    pub fn as_tag(&self) -> Option<&TagRow> {
        match self {
            Row::Tag(r) => Some(r),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_commit_row() {
        let commit = CommitRow {
            id: "abc123".to_string(),
            short_id: "abc123".to_string(),
            message: "Initial commit".to_string(),
            author: "elvis".to_string(),
            author_email: "elvis@example.com".to_string(),
            date: Utc::now(),
            committer: "elvis".to_string(),
            committer_email: "elvis@example.com".to_string(),
            committer_date: Utc::now(),
            parents: vec![],
        };
        assert_eq!(commit.author, "elvis");
    }

    #[test]
    fn test_row_as_commit() {
        let commit = CommitRow {
            id: "abc123".to_string(),
            short_id: "abc123".to_string(),
            message: "test".to_string(),
            author: "test".to_string(),
            author_email: "test@test.com".to_string(),
            date: Utc::now(),
            committer: "test".to_string(),
            committer_email: "test@test.com".to_string(),
            committer_date: Utc::now(),
            parents: vec![],
        };
        let row = Row::Commit(commit);
        assert!(row.as_commit().is_some());
        assert!(row.as_branch().is_none());
    }
}
