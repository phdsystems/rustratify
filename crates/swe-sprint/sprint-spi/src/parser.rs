//! Parsing traits for converting between markdown and domain models.

use async_trait::async_trait;
use sprint_common::{SprintBoard, Backlog, SprintError};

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
