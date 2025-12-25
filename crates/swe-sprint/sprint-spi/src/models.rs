//! Core domain models for the sprint management system.
//!
//! This module provides the fundamental data structures used across the sprint management
//! system, including tasks, epics, boards, and backlog items.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ============================================================
// Task-related types
// ============================================================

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

// ============================================================
// Epic-related types
// ============================================================

/// An epic represents a large feature or initiative composed of multiple tasks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Epic {
    /// Unique identifier for the epic
    pub id: String,
    /// Title of the epic
    pub title: String,
    /// Detailed description of the epic
    pub description: Option<String>,
    /// Tasks that are part of this epic
    pub tasks: Vec<Task>,
}

impl Epic {
    /// Creates a new epic with the given id and title.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            tasks: Vec::new(),
        }
    }

    /// Adds a task to this epic.
    pub fn add_task(&mut self, task: Task) {
        self.tasks.push(task);
    }

    /// Removes a task from this epic by its id.
    pub fn remove_task(&mut self, task_id: &str) -> Option<Task> {
        self.tasks
            .iter()
            .position(|t| t.id == task_id)
            .map(|idx| self.tasks.remove(idx))
    }

    /// Gets a reference to a task by its id.
    pub fn get_task(&self, task_id: &str) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id == task_id)
    }

    /// Gets a mutable reference to a task by its id.
    pub fn get_task_mut(&mut self, task_id: &str) -> Option<&mut Task> {
        self.tasks.iter_mut().find(|t| t.id == task_id)
    }

    /// Returns the number of tasks in this epic.
    pub fn task_count(&self) -> usize {
        self.tasks.len()
    }
}

// ============================================================
// Sprint Board types
// ============================================================

/// A sprint board represents a collection of epics and tasks for a specific time period.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SprintBoard {
    /// Title of the sprint board
    pub title: String,
    /// Description of the sprint goals and objectives
    pub description: Option<String>,
    /// Epics included in this sprint
    pub epics: Vec<Epic>,
    /// Start date of the sprint
    pub start_date: Option<DateTime<Utc>>,
    /// End date of the sprint
    pub end_date: Option<DateTime<Utc>>,
    /// Additional metadata as key-value pairs
    pub metadata: HashMap<String, String>,
}

impl SprintBoard {
    /// Creates a new sprint board with the given title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            epics: Vec::new(),
            start_date: None,
            end_date: None,
            metadata: HashMap::new(),
        }
    }

    /// Sets the sprint date range.
    pub fn set_dates(&mut self, start: DateTime<Utc>, end: DateTime<Utc>) {
        self.start_date = Some(start);
        self.end_date = Some(end);
    }

    /// Adds an epic to the sprint board.
    pub fn add_epic(&mut self, epic: Epic) {
        self.epics.push(epic);
    }

    /// Removes an epic from the sprint board by its id.
    pub fn remove_epic(&mut self, epic_id: &str) -> Option<Epic> {
        self.epics
            .iter()
            .position(|e| e.id == epic_id)
            .map(|idx| self.epics.remove(idx))
    }

    /// Gets a reference to an epic by its id.
    pub fn get_epic(&self, epic_id: &str) -> Option<&Epic> {
        self.epics.iter().find(|e| e.id == epic_id)
    }

    /// Gets a mutable reference to an epic by its id.
    pub fn get_epic_mut(&mut self, epic_id: &str) -> Option<&mut Epic> {
        self.epics.iter_mut().find(|e| e.id == epic_id)
    }

    /// Returns the total number of tasks across all epics.
    pub fn total_task_count(&self) -> usize {
        self.epics.iter().map(|e| e.task_count()).sum()
    }

    /// Adds or updates a metadata entry.
    pub fn set_metadata(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.metadata.insert(key.into(), value.into());
    }

    /// Gets a metadata value by key.
    pub fn get_metadata(&self, key: &str) -> Option<&String> {
        self.metadata.get(key)
    }
}

// ============================================================
// Backlog types
// ============================================================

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

// ============================================================
// Type aliases
// ============================================================

/// A collection of backlog items.
pub type Backlog = Vec<BacklogItem>;

/// Alias for task status to represent work item status.
pub type WorkItemStatus = TaskStatus;
