//! Synchronization traits for maintaining consistency between backlogs and sprint boards.

use async_trait::async_trait;
use sprint_common::{SprintBoard, Backlog, SprintError, WorkItemStatus};
use std::collections::HashSet;

/// Status information about synchronization between a backlog and sprint board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncStatus {
    /// Whether the backlog and sprint board are in sync.
    pub in_sync: bool,

    /// Work item IDs that exist in the backlog but not in the sprint board.
    pub missing_in_sprint: HashSet<String>,

    /// Work item IDs that exist in the sprint board but not in the backlog.
    pub missing_in_backlog: HashSet<String>,

    /// Work item IDs where the status differs between backlog and sprint board.
    pub status_drift: Vec<StatusDrift>,
}

/// Represents a status mismatch between backlog and sprint board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusDrift {
    /// The work item ID with status drift.
    pub work_item_id: String,

    /// Status in the backlog.
    pub backlog_status: WorkItemStatus,

    /// Status in the sprint board.
    pub sprint_status: WorkItemStatus,
}

/// Trait for synchronizing backlogs with sprint boards.
///
/// Implementors provide logic to keep backlog and sprint board data consistent.
#[async_trait]
pub trait SyncProvider: Send + Sync {
    /// Synchronizes work items from a backlog to a sprint board.
    ///
    /// # Arguments
    ///
    /// * `backlog` - The source backlog.
    /// * `board` - The target sprint board to update.
    ///
    /// # Returns
    ///
    /// The updated sprint board with synchronized data.
    ///
    /// # Errors
    ///
    /// Returns an error if synchronization fails.
    async fn sync_backlog_to_sprint(
        &self,
        backlog: &Backlog,
        board: &SprintBoard,
    ) -> Result<SprintBoard, SprintError>;

    /// Detects drift between a backlog and sprint board.
    ///
    /// # Arguments
    ///
    /// * `backlog` - The backlog to compare.
    /// * `board` - The sprint board to compare.
    ///
    /// # Returns
    ///
    /// A list of work item IDs that have drifted between the two sources.
    ///
    /// # Errors
    ///
    /// Returns an error if drift detection fails.
    async fn detect_drift(
        &self,
        backlog: &Backlog,
        board: &SprintBoard,
    ) -> Result<Vec<String>, SprintError>;

    /// Gets the current synchronization status.
    ///
    /// # Arguments
    ///
    /// * `backlog` - The backlog to check.
    /// * `board` - The sprint board to check.
    ///
    /// # Returns
    ///
    /// Detailed synchronization status information.
    ///
    /// # Errors
    ///
    /// Returns an error if the status check fails.
    async fn get_sync_status(
        &self,
        backlog: &Backlog,
        board: &SprintBoard,
    ) -> Result<SyncStatus, SprintError>;
}
