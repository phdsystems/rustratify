//! Epic management types.

use crate::task::Task;
use serde::{Deserialize, Serialize};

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
