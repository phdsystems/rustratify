//! Synchronization implementation for keeping backlogs and sprint boards in sync.

use async_trait::async_trait;
use sprint_common::{Backlog, SprintBoard, SprintError, TaskStatus};
use sprint_spi::sync::{StatusDrift, SyncStatus};
use sprint_spi::SyncProvider;
use std::collections::{HashMap, HashSet};

/// Default implementation of the SyncProvider trait.
///
/// This implementation provides synchronization logic to keep backlog items
/// and sprint board tasks in sync, detecting drift and resolving conflicts.
pub struct DefaultSyncProvider {
    /// Configuration for sync behavior
    config: SyncConfig,
}

/// Configuration for synchronization behavior.
#[derive(Debug, Clone)]
pub struct SyncConfig {
    /// Whether to automatically propagate status changes from sprint to backlog
    pub auto_propagate_status: bool,
    /// Whether to allow removing items from sprint that don't exist in backlog
    pub allow_orphan_removal: bool,
    /// Whether to automatically add missing backlog items to sprint
    pub auto_add_missing: bool,
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            auto_propagate_status: true,
            allow_orphan_removal: false,
            auto_add_missing: false,
        }
    }
}

impl DefaultSyncProvider {
    /// Creates a new sync provider with default configuration.
    pub fn new() -> Self {
        Self {
            config: SyncConfig::default(),
        }
    }

    /// Creates a new sync provider with custom configuration.
    pub fn with_config(config: SyncConfig) -> Self {
        Self { config }
    }

    /// Extracts all task IDs from a sprint board.
    fn extract_sprint_task_ids(&self, board: &SprintBoard) -> HashSet<String> {
        board
            .epics
            .iter()
            .flat_map(|epic| epic.tasks.iter())
            .map(|task| task.id.clone())
            .collect()
    }

    /// Extracts all item IDs from a backlog.
    fn extract_backlog_item_ids(&self, backlog: &Backlog) -> HashSet<String> {
        backlog.iter().map(|item| item.id.clone()).collect()
    }

    /// Builds a map of backlog items by ID for quick lookup.
    fn build_backlog_map<'a>(&self, backlog: &'a Backlog) -> HashMap<String, &'a sprint_common::BacklogItem> {
        backlog.iter().map(|item| (item.id.clone(), item)).collect()
    }

    /// Builds a map of sprint tasks by ID for quick lookup.
    fn build_sprint_task_map<'a>(
        &self,
        board: &'a SprintBoard,
    ) -> HashMap<String, &'a sprint_common::Task> {
        board
            .epics
            .iter()
            .flat_map(|epic| epic.tasks.iter())
            .map(|task| (task.id.clone(), task))
            .collect()
    }

    /// Detects status drift between backlog items and sprint tasks.
    fn detect_status_drift(
        &self,
        backlog: &Backlog,
        board: &SprintBoard,
    ) -> Vec<StatusDrift> {
        let backlog_map = self.build_backlog_map(backlog);
        let sprint_map = self.build_sprint_task_map(board);

        let mut drift = Vec::new();

        // Check for status differences
        for (id, sprint_task) in &sprint_map {
            if let Some(backlog_item) = backlog_map.get(id) {
                if sprint_task.status != backlog_item.status {
                    drift.push(StatusDrift {
                        work_item_id: id.clone(),
                        backlog_status: backlog_item.status,
                        sprint_status: sprint_task.status,
                    });
                }
            }
        }

        drift
    }
}

impl Default for DefaultSyncProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SyncProvider for DefaultSyncProvider {
    async fn sync_backlog_to_sprint(
        &self,
        backlog: &Backlog,
        board: &SprintBoard,
    ) -> Result<SprintBoard, SprintError> {
        let mut updated_board = board.clone();
        let backlog_map = self.build_backlog_map(backlog);

        // Update each task in the sprint board
        for epic in &mut updated_board.epics {
            for task in &mut epic.tasks {
                if let Some(backlog_item) = backlog_map.get(&task.id) {
                    // Sync metadata from backlog to sprint
                    task.priority = backlog_item.priority;
                    task.effort = backlog_item.effort;

                    // Only sync status if configured to do so
                    if self.config.auto_propagate_status {
                        // Don't overwrite sprint DONE status with backlog status
                        // (sprint is source of truth for completion)
                        if task.status != TaskStatus::Done {
                            task.status = backlog_item.status;
                        }
                    }
                }
            }
        }

        // Optionally add missing backlog items to sprint
        if self.config.auto_add_missing {
            let sprint_ids = self.extract_sprint_task_ids(&updated_board);
            let missing_items: Vec<_> = backlog
                .iter()
                .filter(|item| !sprint_ids.contains(&item.id))
                .collect();

            // For now, we don't automatically add items as we don't know which epic they belong to
            // This would require additional logic or configuration
            if !missing_items.is_empty() {
                return Err(SprintError::SyncError(format!(
                    "Cannot automatically add {} missing backlog items without epic mapping",
                    missing_items.len()
                )));
            }
        }

        Ok(updated_board)
    }

    async fn detect_drift(
        &self,
        backlog: &Backlog,
        board: &SprintBoard,
    ) -> Result<Vec<String>, SprintError> {
        let backlog_ids = self.extract_backlog_item_ids(backlog);
        let sprint_ids = self.extract_sprint_task_ids(board);

        let mut drifted = Vec::new();

        // Items in sprint but not in backlog (orphans)
        for id in &sprint_ids {
            if !backlog_ids.contains(id) {
                drifted.push(id.clone());
            }
        }

        // Items with status drift
        let status_drift = self.detect_status_drift(backlog, board);
        for drift in status_drift {
            if !drifted.contains(&drift.work_item_id) {
                drifted.push(drift.work_item_id);
            }
        }

        Ok(drifted)
    }

    async fn get_sync_status(
        &self,
        backlog: &Backlog,
        board: &SprintBoard,
    ) -> Result<SyncStatus, SprintError> {
        let backlog_ids = self.extract_backlog_item_ids(backlog);
        let sprint_ids = self.extract_sprint_task_ids(board);

        // Find items missing in sprint
        let missing_in_sprint: HashSet<String> = backlog_ids
            .difference(&sprint_ids)
            .cloned()
            .collect();

        // Find items missing in backlog (orphans)
        let missing_in_backlog: HashSet<String> = sprint_ids
            .difference(&backlog_ids)
            .cloned()
            .collect();

        // Detect status drift
        let status_drift = self.detect_status_drift(backlog, board);

        let in_sync = missing_in_sprint.is_empty()
            && missing_in_backlog.is_empty()
            && status_drift.is_empty();

        Ok(SyncStatus {
            in_sync,
            missing_in_sprint,
            missing_in_backlog,
            status_drift,
        })
    }
}

/// Helper to generate a sync report as a human-readable string.
pub fn format_sync_status(status: &SyncStatus) -> String {
    let mut report = String::new();

    if status.in_sync {
        report.push_str("Backlog and sprint board are in sync.\n");
        return report;
    }

    report.push_str("Synchronization Issues Detected:\n\n");

    if !status.missing_in_sprint.is_empty() {
        report.push_str(&format!(
            "Missing in Sprint ({} items):\n",
            status.missing_in_sprint.len()
        ));
        for id in &status.missing_in_sprint {
            report.push_str(&format!("  - {}\n", id));
        }
        report.push('\n');
    }

    if !status.missing_in_backlog.is_empty() {
        report.push_str(&format!(
            "Orphaned in Sprint ({} items):\n",
            status.missing_in_backlog.len()
        ));
        for id in &status.missing_in_backlog {
            report.push_str(&format!("  - {}\n", id));
        }
        report.push('\n');
    }

    if !status.status_drift.is_empty() {
        report.push_str(&format!(
            "Status Drift ({} items):\n",
            status.status_drift.len()
        ));
        for drift in &status.status_drift {
            report.push_str(&format!(
                "  - {}: Backlog={:?}, Sprint={:?}\n",
                drift.work_item_id, drift.backlog_status, drift.sprint_status
            ));
        }
        report.push('\n');
    }

    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use sprint_common::{BacklogItem, Epic, Priority, Effort, Task};

    #[tokio::test]
    async fn test_sync_status_in_sync() {
        let provider = DefaultSyncProvider::new();

        let mut backlog = Vec::new();
        backlog.push(
            BacklogItem::new("TASK-001", "Task 1")
                .with_priority(Priority::P0)
                .with_effort(Effort::M)
        );

        let mut board = SprintBoard::new("Test Sprint");
        let mut epic = Epic::new("epic-1", "Epic 1");
        let task = Task::new("TASK-001", "Task 1");
        epic.add_task(task);
        board.add_epic(epic);

        let status = provider.get_sync_status(&backlog, &board).await.unwrap();
        assert!(status.in_sync);
    }

    #[tokio::test]
    async fn test_sync_status_missing_in_sprint() {
        let provider = DefaultSyncProvider::new();

        let mut backlog = Vec::new();
        backlog.push(BacklogItem::new("TASK-001", "Task 1"));
        backlog.push(BacklogItem::new("TASK-002", "Task 2"));

        let mut board = SprintBoard::new("Test Sprint");
        let mut epic = Epic::new("epic-1", "Epic 1");
        let task = Task::new("TASK-001", "Task 1");
        epic.add_task(task);
        board.add_epic(epic);

        let status = provider.get_sync_status(&backlog, &board).await.unwrap();
        assert!(!status.in_sync);
        assert_eq!(status.missing_in_sprint.len(), 1);
        assert!(status.missing_in_sprint.contains("TASK-002"));
    }

    #[tokio::test]
    async fn test_sync_status_orphaned_in_sprint() {
        let provider = DefaultSyncProvider::new();

        let mut backlog = Vec::new();
        backlog.push(BacklogItem::new("TASK-001", "Task 1"));

        let mut board = SprintBoard::new("Test Sprint");
        let mut epic = Epic::new("epic-1", "Epic 1");
        let task1 = Task::new("TASK-001", "Task 1");
        let task2 = Task::new("TASK-002", "Task 2");
        epic.add_task(task1);
        epic.add_task(task2);
        board.add_epic(epic);

        let status = provider.get_sync_status(&backlog, &board).await.unwrap();
        assert!(!status.in_sync);
        assert_eq!(status.missing_in_backlog.len(), 1);
        assert!(status.missing_in_backlog.contains("TASK-002"));
    }

    #[tokio::test]
    async fn test_detect_drift() {
        let provider = DefaultSyncProvider::new();

        let mut backlog = Vec::new();
        backlog.push(BacklogItem::new("TASK-001", "Task 1"));
        backlog.push(BacklogItem::new("TASK-002", "Task 2"));

        let mut board = SprintBoard::new("Test Sprint");
        let mut epic = Epic::new("epic-1", "Epic 1");
        let task1 = Task::new("TASK-001", "Task 1");
        let task2 = Task::new("TASK-003", "Task 3"); // Orphan
        epic.add_task(task1);
        epic.add_task(task2);
        board.add_epic(epic);

        let drift = provider.detect_drift(&backlog, &board).await.unwrap();
        assert_eq!(drift.len(), 1);
        assert!(drift.contains(&"TASK-003".to_string()));
    }
}
