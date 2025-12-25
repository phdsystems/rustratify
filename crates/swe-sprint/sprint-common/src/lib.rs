//! Common types and utilities for the sprint management system.
//!
//! This crate provides the core data structures used across the sprint management
//! system, including tasks, epics, boards, and backlog items.

pub mod backlog;
pub mod board;
pub mod epic;
pub mod error;
pub mod task;

// Re-export all public types
pub use backlog::BacklogItem;
pub use board::SprintBoard;
pub use epic::Epic;
pub use error::SprintError;
pub use task::{Effort, Priority, Task, TaskStatus};

// Type aliases for convenience
/// A collection of backlog items.
pub type Backlog = Vec<BacklogItem>;

/// Alias for task status to represent work item status.
pub type WorkItemStatus = TaskStatus;
