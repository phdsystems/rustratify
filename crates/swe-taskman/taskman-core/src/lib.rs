//! Task Manager Core Implementation
//!
//! This module provides the concrete implementations of the task management system.
//! It includes:
//! - DefaultTaskManager: Main task manager implementation
//! - DefaultQueueManager: Priority queue with concurrency control
//! - DefaultScheduler: Cron-based scheduling
//! - DefaultDependencyManager: Dependency graph with cycle detection
//! - DefaultTaskExecutor: Process execution with streaming output

pub mod dependency;
pub mod executor;
pub mod manager;
pub mod queue;
pub mod scheduler;
pub mod sqlite_storage;
pub mod storage;

pub use dependency::DefaultDependencyManager;
pub use executor::DefaultTaskExecutor;
pub use manager::DefaultTaskManager;
pub use queue::DefaultQueueManager;
pub use scheduler::DefaultScheduler;
pub use sqlite_storage::SqliteStorage;
pub use storage::InMemoryStorage;
