//! Filter types for Git queries

use chrono::{DateTime, Utc};

/// Filter for commit queries
#[derive(Debug, Clone, Default)]
pub struct CommitFilter {
    /// Filter by author name or email
    pub author: Option<String>,
    /// Filter commits since this date
    pub since: Option<DateTime<Utc>>,
    /// Filter commits until this date
    pub until: Option<DateTime<Utc>>,
    /// Filter by message content
    pub message_contains: Option<String>,
    /// Filter by file path
    pub path: Option<String>,
    /// Starting commit (defaults to HEAD)
    pub from: Option<String>,
    /// Maximum number of commits to return
    pub limit: Option<usize>,
    /// Number of commits to skip
    pub offset: Option<usize>,
}

impl CommitFilter {
    pub fn new() -> Self {
        Self::default()
    }

    // Generate setter methods for Option<String> fields
    test_utils::builder_setters! {
        /// Filter by author name or email
        author => with_author,
        /// Filter by message content
        message_contains => with_message_contains,
        /// Filter by file path
        path => with_path,
    }

    // DateTime and usize setters need typed macro
    test_utils::builder_setters_typed! {
        /// Filter commits since this date
        since: DateTime<Utc> => with_since [option],
        /// Filter commits until this date
        until: DateTime<Utc> => with_until [option],
        /// Maximum number of commits to return
        limit: usize => with_limit [option],
        /// Number of commits to skip
        offset: usize => with_offset [option],
    }
}

/// Filter for branch queries
#[derive(Debug, Clone, Default)]
pub struct BranchFilter {
    /// Filter by name pattern (glob)
    pub name_pattern: Option<String>,
    /// Filter by remote name
    pub remote: Option<String>,
    /// Filter by merged status
    pub merged: Option<bool>,
    /// Filter branches containing this commit
    pub contains_commit: Option<String>,
}

impl BranchFilter {
    pub fn new() -> Self {
        Self::default()
    }

    // Generate setter methods for Option<String> fields
    test_utils::builder_setters! {
        /// Filter by name pattern (glob)
        name_pattern => with_name_pattern,
        /// Filter by remote name
        remote => with_remote,
    }

    pub fn merged_only(mut self) -> Self {
        self.merged = Some(true);
        self
    }

    pub fn unmerged_only(mut self) -> Self {
        self.merged = Some(false);
        self
    }
}

/// Filter for tag queries
#[derive(Debug, Clone, Default)]
pub struct TagFilter {
    /// Filter by name pattern (glob)
    pub name_pattern: Option<String>,
    /// Filter by commit
    pub commit: Option<String>,
    /// Filter by annotated status
    pub annotated: Option<bool>,
}

impl TagFilter {
    pub fn new() -> Self {
        Self::default()
    }

    // Generate setter methods for Option<String> fields
    test_utils::builder_setters! {
        /// Filter by name pattern (glob)
        name_pattern => with_name_pattern,
    }
}

/// Filter for diff queries
#[derive(Debug, Clone, Default)]
pub struct DiffFilter {
    /// Commit to diff (defaults to working tree vs HEAD)
    pub commit: Option<String>,
    /// Compare against this commit
    pub compare_to: Option<String>,
    /// Filter by file path
    pub path: Option<String>,
    /// Include stats only (no patch)
    pub stats_only: bool,
}

impl DiffFilter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn for_commit(commit: impl Into<String>) -> Self {
        Self {
            commit: Some(commit.into()),
            ..Default::default()
        }
    }

    pub fn compare(from: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            commit: Some(from.into()),
            compare_to: Some(to.into()),
            ..Default::default()
        }
    }

    // Generate setter methods for Option<String> fields
    test_utils::builder_setters! {
        /// Filter by file path
        path => with_path,
    }

    pub fn stats_only(mut self) -> Self {
        self.stats_only = true;
        self
    }
}

/// Filter for blame queries
#[derive(Debug, Clone)]
pub struct BlameFilter {
    /// File path to blame
    pub file: String,
    /// Starting line (1-indexed)
    pub start_line: Option<usize>,
    /// Ending line (1-indexed, inclusive)
    pub end_line: Option<usize>,
    /// Commit to blame at (defaults to HEAD)
    pub commit: Option<String>,
}

impl BlameFilter {
    pub fn new(file: impl Into<String>) -> Self {
        Self {
            file: file.into(),
            start_line: None,
            end_line: None,
            commit: None,
        }
    }

    pub fn with_lines(mut self, start: usize, end: usize) -> Self {
        self.start_line = Some(start);
        self.end_line = Some(end);
        self
    }

    // Generate setter methods for Option<String> fields
    test_utils::builder_setters! {
        /// Commit to blame at (defaults to HEAD)
        commit => at_commit,
    }
}

/// Filter for file queries
#[derive(Debug, Clone, Default)]
pub struct FileFilter {
    /// Commit or tree to list files from (defaults to HEAD)
    pub commit: Option<String>,
    /// Path prefix to filter
    pub path: Option<String>,
    /// Include only directories
    pub dirs_only: bool,
    /// Include only files
    pub files_only: bool,
    /// Recurse into subdirectories
    pub recursive: bool,
}

impl FileFilter {
    pub fn new() -> Self {
        Self {
            recursive: true,
            ..Default::default()
        }
    }

    // Generate setter methods for Option<String> fields
    test_utils::builder_setters! {
        /// Commit or tree to list files from (defaults to HEAD)
        commit => at_commit,
        /// Path prefix to filter
        path => with_path,
    }

    pub fn dirs_only(mut self) -> Self {
        self.dirs_only = true;
        self.files_only = false;
        self
    }

    pub fn files_only(mut self) -> Self {
        self.files_only = true;
        self.dirs_only = false;
        self
    }

    pub fn non_recursive(mut self) -> Self {
        self.recursive = false;
        self
    }
}
