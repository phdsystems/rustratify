//! Sprint board management types.

use crate::epic::Epic;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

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
