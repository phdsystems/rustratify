//! Service Provider Interface (SPI) for the sprint management system.
//!
//! This crate defines the core traits that must be implemented by providers
//! for storage, synchronization, and parsing functionality.

pub mod storage;
pub mod sync;
pub mod parser;

// Re-export all traits for convenience
pub use storage::{SprintStorage, BacklogStorage};
pub use sync::{SyncProvider, SyncStatus};
pub use parser::MarkdownParser;
