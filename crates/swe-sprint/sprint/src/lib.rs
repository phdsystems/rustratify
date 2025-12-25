//! Sprint - Sprint Board Management (SEA Pattern Facade)
//!
//! This crate provides sprint board management capabilities for AI Agent and Engineer
//! workflow collaboration, following the SEA (Service-Extension-API) architecture pattern.
//!
//! # Architecture Layers
//!
//! - **sprint-spi**: Service Provider Interface with domain models, errors, and provider traits
//! - **sprint-core**: Core implementation (markdown parser, sync engine, file watcher)
//! - **sprint** (this crate): Public facade that re-exports all APIs
//!
//! # Example
//!
//! ```rust
//! use sprint::{SprintBoard, Task, Epic, Priority, Effort, TaskStatus};
//!
//! fn example() {
//!     // Create a sprint board
//!     let mut board = SprintBoard::new("Sprint 1: Core Features");
//!
//!     // Create an epic
//!     let mut epic = Epic::new("epic-1", "Markdown Parser");
//!     epic.description = Some("Implement markdown parsing functionality".to_string());
//!
//!     // Create a task
//!     let mut task = Task::new("SPR-001", "Implement markdown parser");
//!     task.description = Some("Parse sprint boards from markdown files".to_string());
//!     task.status = TaskStatus::InProgress;
//!     task.priority = Priority::P0;
//!     task.effort = Effort::L;
//!     task.assignee = Some("alice".to_string());
//!
//!     // Add task to epic and epic to board
//!     epic.add_task(task);
//!     board.add_epic(epic);
//!
//!     println!("Sprint: {}", board.title);
//!     println!("Tasks: {}", board.total_task_count());
//! }
//! ```
//!
//! # Features
//!
//! - **Git-Native**: Markdown-based storage that's git-friendly
//! - **AI-Friendly**: Clear APIs for AI agents to read and update sprint status
//! - **Bidirectional Sync**: Sync between backlog and sprint boards
//! - **SEA Architecture**: Clean separation of concerns across layers

// ============================================================
// Re-export SPI types (models, errors, traits)
// ============================================================
pub use sprint_spi::*;

// ============================================================
// Re-export core implementations
// ============================================================
pub use sprint_core::{
    DefaultSyncProvider,
    SprintMarkdownParser,
    BacklogMarkdownParser,
    SprintFileWatcher,
};

// ============================================================
// Convenience functions
// ============================================================

/// Get the version of the sprint module.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert_eq!(version(), "0.1.0");
    }
}
