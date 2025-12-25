//! Storage traits for sprint boards and backlogs.

use async_trait::async_trait;
use sprint_common::{SprintBoard, Backlog, SprintError};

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
