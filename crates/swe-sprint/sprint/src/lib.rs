//! Sprint - Sprint Board Management (SEA Pattern Facade)
//!
//! This crate provides sprint board management capabilities for AI Agent and Engineer
//! workflow collaboration, following the SEA (Service-Extension-API) architecture pattern.
//!
//! # Architecture Layers
//!
//! - **sprint-common**: Core types (Task, Epic, SprintBoard, BacklogItem, errors)
//! - **sprint-spi**: Provider traits for storage, sync, and parsing
//! - **sprint-core**: Implementation (markdown parser, sync engine, storage) - *Coming Soon*
//! - **sprint** (this crate): Facade that re-exports all public APIs
//!
//! # Example
//!
//! ```rust,no_run
//! use sprint::{SprintBoard, Task, TaskStatus};
//!
//! // Note: Full functionality requires sprint-core implementation
//! fn example() {
//!     // Create a task
//!     let task = Task {
//!         id: "SPR-001".to_string(),
//!         title: "Implement markdown parser".to_string(),
//!         description: Some("Parse sprint boards from markdown files".to_string()),
//!         status: TaskStatus::InProgress,
//!         priority: sprint::Priority::P0,
//!         assignee: Some("alice".to_string()),
//!         effort: Some(sprint::Effort::Large),
//!         labels: vec!["parser".to_string()],
//!         created_at: chrono::Utc::now(),
//!         updated_at: chrono::Utc::now(),
//!         due_date: None,
//!         metadata: None,
//!     };
//!
//!     println!("Task: {} - {}", task.id, task.title);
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
// Re-export common types and errors
// ============================================================
pub use sprint_common::*;

// ============================================================
// Re-export SPI traits for implementors
// ============================================================
pub use sprint_spi::*;

// ============================================================
// Re-export core implementations (when available)
// ============================================================
// TODO: Uncomment when sprint-core is implemented
// pub use sprint_core::*;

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
