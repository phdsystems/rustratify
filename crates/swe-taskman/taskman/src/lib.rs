//! Task Manager Facade
//!
//! This crate re-exports the public API from all swe-taskman layers,
//! providing a convenient single import for consumers.

// Re-export all types from SPI (models, errors, provider traits)
pub use taskman_spi::*;

// Re-export API traits
pub use taskman_api::{DependencyManager, QueueManager, Scheduler, TaskEventStream, TaskManager};

// Re-export core implementations
pub use taskman_core::{
    DefaultDependencyManager, DefaultQueueManager, DefaultScheduler, DefaultTaskExecutor,
    DefaultTaskManager, InMemoryStorage, SqliteStorage,
};
