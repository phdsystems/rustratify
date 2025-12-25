//! Task Manager API
//!
//! This module defines the consumer-facing API traits for task management.
//! It provides high-level operations for CRUD, execution, queuing, scheduling,
//! and dependency management.

use async_trait::async_trait;
use futures_core::Stream;
use pin_project_lite::pin_project;
use std::pin::Pin;
use taskman_common::*;

/// Type alias for task event stream
pub type TaskEventStream = Pin<Box<dyn Stream<Item = TaskEvent> + Send>>;

/// Main Task Manager API trait
///
/// Provides comprehensive task management functionality including:
/// - CRUD operations
/// - Task execution and cancellation
/// - Queue management with priority
/// - Cron-based scheduling
/// - Dependency graph management
#[async_trait]
pub trait TaskManager: Send + Sync {
    // ==================== CRUD Operations ====================

    /// Create a new task
    async fn create_task(&self, request: CreateTaskRequest) -> TaskResult<Task>;

    /// Get a task by ID
    async fn get_task(&self, id: &str) -> TaskResult<Option<Task>>;

    /// Update an existing task
    async fn update_task(&self, id: &str, update: UpdateTaskRequest) -> TaskResult<Task>;

    /// Delete a task
    async fn delete_task(&self, id: &str) -> TaskResult<()>;

    /// List tasks with filtering and sorting
    async fn list_tasks(&self, filter: TaskFilter, sort: TaskSort) -> TaskResult<Vec<Task>>;

    // ==================== Execution Control ====================

    /// Run a task and receive events through the returned stream
    ///
    /// Returns the run ID and an event stream for monitoring progress
    async fn run_task(&self, id: &str) -> TaskResult<(u32, TaskEventStream)>;

    /// Cancel a running task
    async fn cancel_task(&self, id: &str) -> TaskResult<()>;

    /// Pause a running task (project tasks only)
    async fn pause_task(&self, id: &str) -> TaskResult<()>;

    /// Resume a paused task
    async fn resume_task(&self, id: &str) -> TaskResult<()>;

    /// Retry a failed task
    async fn retry_task(&self, id: &str) -> TaskResult<(u32, TaskEventStream)>;

    // ==================== Queue Management ====================

    /// Add a task to the execution queue
    ///
    /// Returns the queue position
    async fn enqueue_task(&self, id: &str, priority: Option<TaskPriority>) -> TaskResult<i32>;

    /// Remove a task from the queue
    async fn dequeue_task(&self, id: &str) -> TaskResult<()>;

    /// Reorder tasks in the queue
    ///
    /// `task_ids` should contain task IDs in the desired order
    async fn reorder_queue(&self, task_ids: Vec<String>) -> TaskResult<()>;

    /// Get all tasks currently in the queue
    async fn get_queue(&self) -> TaskResult<Vec<Task>>;

    /// Get the current queue configuration
    async fn get_queue_config(&self) -> TaskResult<QueueConfig>;

    /// Update the queue configuration
    async fn set_queue_config(&self, config: QueueConfig) -> TaskResult<()>;

    // ==================== Scheduling ====================

    /// Schedule a task for future execution
    async fn schedule_task(&self, id: &str, schedule: TaskSchedule) -> TaskResult<()>;

    /// Remove a task's schedule
    async fn unschedule_task(&self, id: &str) -> TaskResult<()>;

    /// Get all scheduled tasks
    async fn get_scheduled_tasks(&self) -> TaskResult<Vec<Task>>;

    /// Get the next N scheduled runs across all tasks
    async fn get_next_runs(&self, limit: usize)
        -> TaskResult<Vec<(String, chrono::DateTime<chrono::Utc>)>>;

    /// Manually trigger a scheduled task
    async fn trigger_scheduled(&self, id: &str) -> TaskResult<(u32, TaskEventStream)>;

    // ==================== Dependency Management ====================

    /// Add a dependency to a task
    async fn add_dependency(&self, id: &str, dependency: TaskDependency) -> TaskResult<()>;

    /// Remove a dependency from a task
    async fn remove_dependency(&self, id: &str, dependent_id: &str) -> TaskResult<()>;

    /// Get the dependency graph for a task
    async fn get_dependency_graph(&self, id: &str) -> TaskResult<DependencyGraph>;

    /// Get all blocked tasks
    async fn get_blocked_tasks(&self) -> TaskResult<Vec<Task>>;

    /// Check if a task is ready to run (all dependencies satisfied)
    async fn is_ready(&self, id: &str) -> TaskResult<bool>;

    /// Get the execution order for a set of tasks (topological sort)
    async fn get_execution_order(&self, task_ids: Vec<String>) -> TaskResult<Vec<String>>;
}

/// Queue manager for priority-based task execution
#[async_trait]
pub trait QueueManager: Send + Sync {
    /// Add a task to the queue with optional priority override
    async fn enqueue(&self, task: Task, priority: Option<TaskPriority>) -> TaskResult<i32>;

    /// Remove a task from the queue
    async fn dequeue(&self, id: &str) -> TaskResult<Option<Task>>;

    /// Get the next task to execute (highest priority, first in)
    async fn peek(&self) -> TaskResult<Option<Task>>;

    /// Get all tasks in the queue
    async fn get_all(&self) -> TaskResult<Vec<Task>>;

    /// Reorder tasks in the queue
    async fn reorder(&self, positions: Vec<(String, i32)>) -> TaskResult<()>;

    /// Get currently running tasks
    async fn get_running(&self) -> TaskResult<Vec<Task>>;

    /// Get pending tasks (queued but not running)
    async fn get_pending(&self) -> TaskResult<Vec<Task>>;

    /// Check if the queue is at max capacity
    fn is_full(&self) -> bool;

    /// Get the number of currently active (running) tasks
    fn active_count(&self) -> usize;

    /// Get the queue configuration
    fn config(&self) -> &QueueConfig;

    /// Update the queue configuration
    async fn set_config(&self, config: QueueConfig) -> TaskResult<()>;
}

/// Scheduler for time-based task execution
#[async_trait]
pub trait Scheduler: Send + Sync {
    /// Register a task schedule
    async fn schedule(&self, task_id: &str, schedule: TaskSchedule) -> TaskResult<()>;

    /// Unregister a task schedule
    async fn unschedule(&self, task_id: &str) -> TaskResult<()>;

    /// Get the next N scheduled runs
    async fn get_next_runs(
        &self,
        limit: usize,
    ) -> TaskResult<Vec<(String, chrono::DateTime<chrono::Utc>)>>;

    /// Manually trigger a scheduled task
    async fn trigger(&self, task_id: &str) -> TaskResult<()>;

    /// Check if a task is scheduled
    async fn is_scheduled(&self, task_id: &str) -> TaskResult<bool>;

    /// Start the scheduler loop
    async fn start(&self) -> TaskResult<()>;

    /// Stop the scheduler loop
    async fn stop(&self) -> TaskResult<()>;
}

/// Dependency graph manager for task dependencies
#[async_trait]
pub trait DependencyManager: Send + Sync {
    /// Add a dependency between tasks
    async fn add_dependency(&self, task_id: &str, dep: TaskDependency) -> TaskResult<()>;

    /// Remove a dependency
    async fn remove_dependency(&self, task_id: &str, dep_id: &str) -> TaskResult<()>;

    /// Get dependencies for a task
    async fn get_dependencies(&self, task_id: &str) -> TaskResult<Vec<TaskDependency>>;

    /// Get dependents for a task (tasks that depend on this one)
    async fn get_dependents(&self, task_id: &str) -> TaskResult<Vec<String>>;

    /// Check if a task is blocked by dependencies
    async fn is_blocked(&self, task_id: &str) -> TaskResult<bool>;

    /// Check if a task is ready (all dependencies satisfied)
    async fn is_ready(&self, task_id: &str) -> TaskResult<bool>;

    /// Get the execution order for a set of tasks (topological sort)
    async fn get_execution_order(&self, task_ids: Vec<String>) -> TaskResult<Vec<String>>;

    /// Detect cycles in the dependency graph
    async fn detect_cycles(&self) -> TaskResult<Vec<Vec<String>>>;

    /// Build the full dependency graph for visualization
    async fn build_graph(&self, task_ids: Vec<String>) -> TaskResult<DependencyGraph>;

    /// Notify that a task has completed (to update blocked tasks)
    async fn notify_completion(&self, task_id: &str, status: TaskStatus) -> TaskResult<Vec<String>>;
}
