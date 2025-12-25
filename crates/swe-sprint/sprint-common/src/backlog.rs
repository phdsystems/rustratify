//! Backlog item management types.

use crate::task::{Effort, Priority, TaskStatus};
use serde::{Deserialize, Serialize};

/// Represents an item in the product backlog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BacklogItem {
    /// Unique identifier for the backlog item
    pub id: String,
    /// Feature name or summary
    pub feature: String,
    /// Priority level for this backlog item
    pub priority: Priority,
    /// Estimated effort required
    pub effort: Effort,
    /// Current status of the backlog item
    pub status: TaskStatus,
    /// Detailed description of the backlog item
    pub description: Option<String>,
    /// Optional reference to the epic this item belongs to
    pub epic_id: Option<String>,
}

impl BacklogItem {
    /// Creates a new backlog item with the given id and feature name.
    pub fn new(id: impl Into<String>, feature: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            feature: feature.into(),
            priority: Priority::default(),
            effort: Effort::default(),
            status: TaskStatus::Backlog,
            description: None,
            epic_id: None,
        }
    }

    /// Sets the priority for this backlog item.
    pub fn with_priority(mut self, priority: Priority) -> Self {
        self.priority = priority;
        self
    }

    /// Sets the effort estimation for this backlog item.
    pub fn with_effort(mut self, effort: Effort) -> Self {
        self.effort = effort;
        self
    }

    /// Associates this backlog item with an epic.
    pub fn with_epic(mut self, epic_id: impl Into<String>) -> Self {
        self.epic_id = Some(epic_id.into());
        self
    }

    /// Sets the description for this backlog item.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Updates the status of this backlog item.
    pub fn set_status(&mut self, status: TaskStatus) {
        self.status = status;
    }

    /// Checks if this backlog item is associated with an epic.
    pub fn has_epic(&self) -> bool {
        self.epic_id.is_some()
    }
}
