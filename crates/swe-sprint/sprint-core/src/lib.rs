//! Core implementation for the sprint management system.
//!
//! This crate contains the business logic implementations for sprint boards,
//! backlog management, synchronization, and file watching. It is NOT meant
//! for direct consumption - use the `swe-sprint` facade crate instead.

#![doc(hidden)]

// Internal modules
pub mod markdown;
pub mod sync;
pub mod watcher;

// Re-export core implementations for the facade
pub use markdown::{SprintMarkdownParser, BacklogMarkdownParser};
pub use sync::DefaultSyncProvider;
pub use watcher::SprintFileWatcher;
