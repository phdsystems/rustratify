//! Provider traits for the sprint management system.
//!
//! This module defines the Service Provider Interface (SPI) traits that must be
//! implemented by providers for storage, synchronization, and parsing functionality.

use async_trait::async_trait;
use std::collections::HashSet;

use crate::errors::SprintError;
use crate::models::{Backlog, SprintBoard, WorkItemStatus};

// ============================================================
// Storage traits
// ============================================================

/// Trait for storing and retrieving sprint boards.
///
/// Implementors provide persistence mechanisms for sprint board data,
/// such as file-based storage, databases, or remote APIs.
#[async_trait]
pub trait SprintStorage: Send + Sync {
    /// Lists all available sprint boards.
    ///
    /// # Returns
    ///
    /// A vector of sprint board identifiers or metadata.
    ///
    /// # Errors
    ///
    /// Returns an error if the listing operation fails.
    async fn list_boards(&self) -> Result<Vec<String>, SprintError>;

    /// Retrieves a sprint board by its identifier.
    ///
    /// # Arguments
    ///
    /// * `id` - The unique identifier of the sprint board.
    ///
    /// # Returns
    ///
    /// The requested sprint board if it exists.
    ///
    /// # Errors
    ///
    /// Returns an error if the board cannot be found or loaded.
    async fn get_board(&self, id: &str) -> Result<SprintBoard, SprintError>;

    /// Saves a sprint board.
    ///
    /// # Arguments
    ///
    /// * `board` - The sprint board to save.
    ///
    /// # Errors
    ///
    /// Returns an error if the save operation fails.
    async fn save_board(&self, board: &SprintBoard) -> Result<(), SprintError>;

    /// Deletes a sprint board by its identifier.
    ///
    /// # Arguments
    ///
    /// * `id` - The unique identifier of the sprint board to delete.
    ///
    /// # Errors
    ///
    /// Returns an error if the deletion fails or the board doesn't exist.
    async fn delete_board(&self, id: &str) -> Result<(), SprintError>;
}

/// Trait for storing and retrieving backlogs.
///
/// Implementors provide persistence mechanisms for backlog data.
#[async_trait]
pub trait BacklogStorage: Send + Sync {
    /// Lists all available backlogs.
    ///
    /// # Returns
    ///
    /// A vector of backlog identifiers or metadata.
    ///
    /// # Errors
    ///
    /// Returns an error if the listing operation fails.
    async fn list_backlogs(&self) -> Result<Vec<String>, SprintError>;

    /// Retrieves a backlog by its identifier.
    ///
    /// # Arguments
    ///
    /// * `id` - The unique identifier of the backlog.
    ///
    /// # Returns
    ///
    /// The requested backlog if it exists.
    ///
    /// # Errors
    ///
    /// Returns an error if the backlog cannot be found or loaded.
    async fn get_backlog(&self, id: &str) -> Result<Backlog, SprintError>;

    /// Saves a backlog.
    ///
    /// # Arguments
    ///
    /// * `backlog` - The backlog to save.
    ///
    /// # Errors
    ///
    /// Returns an error if the save operation fails.
    async fn save_backlog(&self, backlog: &Backlog) -> Result<(), SprintError>;
}

// ============================================================
// Parser traits
// ============================================================

/// Trait for parsing and serializing sprint boards and backlogs to/from markdown.
///
/// Implementors provide the logic to convert between markdown text representations
/// and structured domain models.
#[async_trait]
pub trait MarkdownParser: Send + Sync {
    /// Parses a markdown string into a sprint board.
    ///
    /// # Arguments
    ///
    /// * `markdown` - The markdown text to parse.
    ///
    /// # Returns
    ///
    /// A parsed sprint board structure.
    ///
    /// # Errors
    ///
    /// Returns an error if the markdown is malformed or cannot be parsed.
    async fn parse_sprint_board(&self, markdown: &str) -> Result<SprintBoard, SprintError>;

    /// Serializes a sprint board to markdown format.
    ///
    /// # Arguments
    ///
    /// * `board` - The sprint board to serialize.
    ///
    /// # Returns
    ///
    /// A markdown string representation of the sprint board.
    ///
    /// # Errors
    ///
    /// Returns an error if serialization fails.
    async fn serialize_sprint_board(&self, board: &SprintBoard) -> Result<String, SprintError>;

    /// Parses a markdown string into a backlog.
    ///
    /// # Arguments
    ///
    /// * `markdown` - The markdown text to parse.
    ///
    /// # Returns
    ///
    /// A parsed backlog structure.
    ///
    /// # Errors
    ///
    /// Returns an error if the markdown is malformed or cannot be parsed.
    async fn parse_backlog(&self, markdown: &str) -> Result<Backlog, SprintError>;

    /// Serializes a backlog to markdown format.
    ///
    /// # Arguments
    ///
    /// * `backlog` - The backlog to serialize.
    ///
    /// # Returns
    ///
    /// A markdown string representation of the backlog.
    ///
    /// # Errors
    ///
    /// Returns an error if serialization fails.
    async fn serialize_backlog(&self, backlog: &Backlog) -> Result<String, SprintError>;
}

// ============================================================
// Synchronization traits
// ============================================================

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
