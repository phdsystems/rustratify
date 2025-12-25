//! Task Manager Service Provider Interface (SPI)
//!
//! This module defines provider traits for task management extensibility.
//! Providers can be implemented to support different storage backends,
//! execution environments, or scheduling systems.

use async_trait::async_trait;
use rustratify::Provider;
use taskman_common::*;

/// Storage provider for task persistence
#[async_trait]
pub trait TaskStorageProvider: Provider + Send + Sync {
    /// Save a task to storage
    async fn save(&self, task: &Task) -> TaskResult<()>;

    /// Load a task from storage
    async fn load(&self, id: &str) -> TaskResult<Option<Task>>;

    /// Delete a task from storage
    async fn delete(&self, id: &str) -> TaskResult<()>;

    /// List tasks with optional filtering and sorting
    async fn list(&self, filter: &TaskFilter, sort: &TaskSort) -> TaskResult<Vec<Task>>;

    /// Count tasks matching filter
    async fn count(&self, filter: &TaskFilter) -> TaskResult<usize>;

    /// Save multiple tasks atomically
    async fn save_batch(&self, tasks: &[Task]) -> TaskResult<()>;
}

/// Execution provider for running tasks
#[async_trait]
pub trait TaskExecutionProvider: Provider + Send + Sync {
    /// Execute a task and return a run ID
    async fn execute(&self, task: &Task) -> TaskResult<u32>;

    /// Cancel a running execution
    async fn cancel(&self, task_id: &str, run_id: u32) -> TaskResult<()>;

    /// Get the status of a running execution
    async fn status(&self, task_id: &str, run_id: u32) -> TaskResult<Option<TaskRunStatus>>;

    /// Check if an execution is still running
    async fn is_running(&self, task_id: &str, run_id: u32) -> TaskResult<bool>;
}

/// Schedule provider for task scheduling
#[async_trait]
pub trait TaskScheduleProvider: Provider + Send + Sync {
    /// Register a task schedule
    async fn register(&self, task_id: &str, schedule: &TaskSchedule) -> TaskResult<()>;

    /// Unregister a task schedule
    async fn unregister(&self, task_id: &str) -> TaskResult<()>;

    /// Update a task schedule
    async fn update(&self, task_id: &str, schedule: &TaskSchedule) -> TaskResult<()>;

    /// Get the next scheduled run time for a task
    async fn next_run(&self, task_id: &str) -> TaskResult<Option<chrono::DateTime<chrono::Utc>>>;

    /// Get all tasks scheduled to run before a given time
    async fn due_before(
        &self,
        time: chrono::DateTime<chrono::Utc>,
    ) -> TaskResult<Vec<(String, chrono::DateTime<chrono::Utc>)>>;

    /// Start the scheduler background task
    async fn start(&self) -> TaskResult<()>;

    /// Stop the scheduler background task
    async fn stop(&self) -> TaskResult<()>;
}

/// Notification provider for task events
#[async_trait]
pub trait TaskNotificationProvider: Provider + Send + Sync {
    /// Notify about a task event
    async fn notify(&self, event: &TaskEvent) -> TaskResult<()>;

    /// Subscribe to task events for a specific task
    async fn subscribe(&self, task_id: &str) -> TaskResult<()>;

    /// Unsubscribe from task events
    async fn unsubscribe(&self, task_id: &str) -> TaskResult<()>;
}
