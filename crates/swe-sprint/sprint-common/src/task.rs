//! Task management types and utilities.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Represents the current status of a task in the sprint workflow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TaskStatus {
    /// Task is in the backlog, not yet planned for a sprint
    Backlog,
    /// Task is planned but not yet started
    ToDo,
    /// Task is actively being worked on
    InProgress,
    /// Task is complete and awaiting review
    InReview,
    /// Task is complete and reviewed
    Done,
}

impl Default for TaskStatus {
    fn default() -> Self {
        Self::Backlog
    }
}

/// Priority level for a task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Priority {
    /// Critical priority - must be done immediately
    P0,
    /// High priority - should be done soon
    P1,
    /// Medium priority - normal task
    P2,
    /// Low priority - can be deferred
    P3,
}

impl Default for Priority {
    fn default() -> Self {
        Self::P2
    }
}

/// Effort estimation for a task using t-shirt sizing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Effort {
    /// Small - less than a day
    S,
    /// Medium - 1-2 days
    M,
    /// Large - 3-5 days
    L,
    /// Extra Large - more than a week
    XL,
}

impl Default for Effort {
    fn default() -> Self {
        Self::M
    }
}

/// A task represents a unit of work in a sprint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    /// Unique identifier for the task
    pub id: String,
    /// Short title summarizing the task
    pub title: String,
    /// Detailed description of the task
    pub description: Option<String>,
    /// Current status of the task
    pub status: TaskStatus,
    /// Priority level
    pub priority: Priority,
    /// Effort estimation
    pub effort: Effort,
    /// Person assigned to work on this task
    pub assignee: Option<String>,
    /// Timestamp when the task was created
    pub created_at: DateTime<Utc>,
    /// Timestamp when the task was last updated
    pub updated_at: DateTime<Utc>,
}

impl Task {
    /// Creates a new task with the given id and title.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        let now = Utc::now();
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            status: TaskStatus::default(),
            priority: Priority::default(),
            effort: Effort::default(),
            assignee: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// Updates the task's status and refreshes the updated_at timestamp.
    pub fn set_status(&mut self, status: TaskStatus) {
        self.status = status;
        self.updated_at = Utc::now();
    }

    /// Assigns the task to a person.
    pub fn assign_to(&mut self, assignee: impl Into<String>) {
        self.assignee = Some(assignee.into());
        self.updated_at = Utc::now();
    }

    /// Updates the task's priority.
    pub fn set_priority(&mut self, priority: Priority) {
        self.priority = priority;
        self.updated_at = Utc::now();
    }

    /// Updates the task's effort estimation.
    pub fn set_effort(&mut self, effort: Effort) {
        self.effort = effort;
        self.updated_at = Utc::now();
    }
}
