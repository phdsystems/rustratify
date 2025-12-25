//! Task Manager Error Types
//!
//! This module defines the error types used throughout the task management system.

use thiserror::Error;

/// Errors that can occur in task management
#[derive(Error, Debug)]
pub enum TaskError {
    #[error("Task not found: {0}")]
    NotFound(String),

    #[error("Task is blocked by dependencies")]
    TaskBlocked(String),

    #[error("Cyclic dependency detected: {0} -> {1}")]
    CyclicDependency(String, String),

    #[error("Failed to spawn process: {0}")]
    ProcessSpawnFailed(String),

    #[error("Process was killed")]
    ProcessKilled,

    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),

    #[error("Invalid cron expression: {0}")]
    InvalidCronExpression(String),

    #[error("Queue is full")]
    QueueFull,

    #[error("Task already in queue")]
    AlreadyQueued,

    #[error("Task not in queue")]
    NotInQueue,

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    SerializationError(String),

    #[error("Storage error: {0}")]
    StorageError(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

/// Result type for task operations
pub type TaskResult<T> = Result<T, TaskError>;
