//! Service Provider Interface (SPI) for the sprint management system.
//!
//! This crate defines the core domain models, error types, and provider traits
//! for the sprint management system following the SEA architecture pattern.
//!
//! # Architecture
//!
//! This SPI layer contains:
//! - **models**: Core domain types (Task, Epic, SprintBoard, BacklogItem)
//! - **errors**: Error types and result aliases
//! - **traits**: Provider traits for storage, parsing, and synchronization
//!
//! By consolidating these into the SPI layer, we eliminate the need for a
//! separate "common" crate and maintain clear architectural boundaries.

pub mod models;
pub mod errors;
pub mod traits;

// Re-export all public types for convenience
pub use models::{
    Backlog, BacklogItem, Effort, Epic, Priority, SprintBoard, Task, TaskStatus, WorkItemStatus,
};

pub use errors::{SprintError, SprintResult};

pub use traits::{
    BacklogStorage, MarkdownParser, SprintStorage, StatusDrift, SyncProvider, SyncStatus,
};
