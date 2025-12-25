//! Task Manager Common Types
//!
//! This module contains shared types, errors, and constants for the task management system.
//! It supports both execution tasks (tests, builds, scripts) and project tasks (kanban items).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

/// Task category - distinguishes execution from project tasks
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskCategory {
    /// Execution tasks: tests, builds, scripts, commands
    Execution,
    /// Project tasks: kanban items, user stories, bugs
    Project,
}

impl Default for TaskCategory {
    fn default() -> Self {
        Self::Project
    }
}

/// Task status for both execution and project tasks
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    /// Not yet started
    Pending,
    /// In queue, waiting to execute
    Queued,
    /// Has schedule, not yet triggered
    Scheduled,
    /// Waiting for dependencies
    Blocked,
    /// Currently executing
    Running,
    /// Execution paused (project tasks only)
    Paused,
    /// Needs review (project tasks only)
    Review,
    /// Successfully completed
    Completed,
    /// Execution failed
    Failed,
    /// Manually cancelled
    Cancelled,
}

impl Default for TaskStatus {
    fn default() -> Self {
        Self::Pending
    }
}

impl TaskStatus {
    /// Returns true if the task is in a terminal state
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Cancelled)
    }

    /// Returns true if the task is currently active
    pub fn is_active(&self) -> bool {
        matches!(self, Self::Running | Self::Queued)
    }
}

/// Task priority levels (ordered from lowest to highest)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskPriority {
    Low = 0,
    Medium = 1,
    High = 2,
    Urgent = 3,
    Critical = 4,
}

impl Default for TaskPriority {
    fn default() -> Self {
        Self::Medium
    }
}

/// Execution task types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionTaskType {
    Test,
    Build,
    Lint,
    Script,
    Deploy,
    Command,
}

/// Schedule type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleType {
    Once,
    Recurring,
}

/// Schedule configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskSchedule {
    pub schedule_type: ScheduleType,
    /// Cron expression for recurring schedules
    pub cron: Option<String>,
    /// Specific time for one-time schedules
    pub run_at: Option<DateTime<Utc>>,
    /// IANA timezone
    pub timezone: Option<String>,
    /// Computed next run time
    pub next_run: Option<DateTime<Utc>>,
    /// Last execution time
    pub last_run: Option<DateTime<Utc>>,
    /// Whether the schedule is enabled
    pub enabled: bool,
}

impl Default for TaskSchedule {
    fn default() -> Self {
        Self {
            schedule_type: ScheduleType::Once,
            cron: None,
            run_at: None,
            timezone: None,
            next_run: None,
            last_run: None,
            enabled: true,
        }
    }
}

/// Dependency type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DependencyType {
    /// Dependency must succeed
    Hard,
    /// Dependency must complete (any status)
    Soft,
}

impl Default for DependencyType {
    fn default() -> Self {
        Self::Hard
    }
}

/// Dependency condition
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DependencyCondition {
    Success,
    Failure,
    Any,
}

impl Default for DependencyCondition {
    fn default() -> Self {
        Self::Success
    }
}

/// Task dependency configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskDependency {
    pub task_id: String,
    pub dependency_type: DependencyType,
    pub condition: DependencyCondition,
}

/// Execution configuration for execution tasks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionConfig {
    pub command: String,
    pub args: Option<Vec<String>>,
    pub cwd: Option<String>,
    pub env: Option<HashMap<String, String>>,
    /// Timeout in milliseconds
    pub timeout: Option<u64>,
    pub retries: Option<u32>,
    /// Retry delay in milliseconds
    pub retry_delay: Option<u64>,
}

/// Task assignee
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskAssignee {
    pub id: String,
    pub name: String,
    pub initials: String,
    pub avatar: Option<String>,
}

/// Unified Task structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub category: TaskCategory,
    pub task_type: Option<ExecutionTaskType>,

    // Common fields
    pub title: String,
    pub description: Option<String>,
    pub status: TaskStatus,
    pub priority: TaskPriority,
    pub tags: Option<Vec<String>>,

    // Ownership
    pub assignee: Option<TaskAssignee>,
    pub created_by: Option<String>,

    // Timing
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub due_date: Option<DateTime<Utc>>,
    /// Estimated duration in minutes
    pub estimated_duration: Option<u32>,

    // Queue/Priority
    /// Position in queue (None = not queued)
    pub queue_position: Option<i32>,

    // Scheduling
    pub schedule: Option<TaskSchedule>,

    // Dependencies
    pub dependencies: Option<Vec<TaskDependency>>,
    /// Tasks that depend on this one
    pub dependents: Option<Vec<String>>,

    // Execution specific
    pub execution: Option<ExecutionConfig>,
    /// Current execution run ID
    pub run_id: Option<u32>,
    /// Exit code from last execution
    pub exit_code: Option<i32>,

    // Project task specific (kanban)
    /// Kanban column ID
    pub column_id: Option<String>,
    pub story_points: Option<u32>,
    pub milestone: Option<String>,
    /// Progress percentage (0-100)
    pub progress: Option<u8>,

    // Metadata
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

impl Task {
    /// Create a new execution task
    pub fn new_execution(id: String, title: String, execution: ExecutionConfig) -> Self {
        let now = Utc::now();
        Self {
            id,
            category: TaskCategory::Execution,
            task_type: Some(ExecutionTaskType::Command),
            title,
            description: None,
            status: TaskStatus::Pending,
            priority: TaskPriority::Medium,
            tags: None,
            assignee: None,
            created_by: None,
            created_at: now,
            updated_at: now,
            started_at: None,
            completed_at: None,
            due_date: None,
            estimated_duration: None,
            queue_position: None,
            schedule: None,
            dependencies: None,
            dependents: None,
            execution: Some(execution),
            run_id: None,
            exit_code: None,
            column_id: None,
            story_points: None,
            milestone: None,
            progress: None,
            metadata: None,
        }
    }

    /// Create a new project task
    pub fn new_project(id: String, title: String) -> Self {
        let now = Utc::now();
        Self {
            id,
            category: TaskCategory::Project,
            task_type: None,
            title,
            description: None,
            status: TaskStatus::Pending,
            priority: TaskPriority::Medium,
            tags: None,
            assignee: None,
            created_by: None,
            created_at: now,
            updated_at: now,
            started_at: None,
            completed_at: None,
            due_date: None,
            estimated_duration: None,
            queue_position: None,
            schedule: None,
            dependencies: None,
            dependents: None,
            execution: None,
            run_id: None,
            exit_code: None,
            column_id: Some("backlog".to_string()),
            story_points: None,
            milestone: None,
            progress: None,
            metadata: None,
        }
    }
}

/// Task execution output line
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskOutput {
    pub timestamp: u64,
    pub stream: String, // "stdout" or "stderr"
    pub line: String,
}

/// Task run status for real-time updates
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskRunStatus {
    pub task_id: String,
    pub run_id: u32,
    pub status: TaskStatus,
    pub progress: Option<u8>,
    pub started_at: DateTime<Utc>,
    pub duration_ms: Option<u64>,
}

/// Task events for real-time streaming
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum TaskEvent {
    Output(TaskOutput),
    Progress(TaskRunStatus),
    Complete(TaskRunStatus),
    Error { task_id: String, error: String },
}

/// Queue configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueConfig {
    /// Maximum number of concurrent tasks
    pub max_concurrent: usize,
    /// Default priority for new tasks
    pub default_priority: TaskPriority,
    /// Whether to auto-start tasks when added to queue
    pub auto_start: bool,
}

impl Default for QueueConfig {
    fn default() -> Self {
        Self {
            max_concurrent: 4,
            default_priority: TaskPriority::Medium,
            auto_start: true,
        }
    }
}

/// Task filter criteria
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TaskFilter {
    pub category: Option<TaskCategory>,
    pub status: Option<Vec<TaskStatus>>,
    pub priority: Option<Vec<TaskPriority>>,
    pub assignee_id: Option<String>,
    pub tags: Option<Vec<String>>,
    pub search: Option<String>,
    pub due_before: Option<DateTime<Utc>>,
    pub due_after: Option<DateTime<Utc>>,
    pub column_id: Option<String>,
}

/// Task sort options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskSort {
    pub field: TaskSortField,
    pub direction: SortDirection,
}

impl Default for TaskSort {
    fn default() -> Self {
        Self {
            field: TaskSortField::CreatedAt,
            direction: SortDirection::Desc,
        }
    }
}

/// Fields available for sorting
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskSortField {
    Priority,
    DueDate,
    CreatedAt,
    UpdatedAt,
    Title,
    QueuePosition,
}

/// Sort direction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortDirection {
    Asc,
    Desc,
}

/// Create task request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTaskRequest {
    pub category: TaskCategory,
    pub task_type: Option<ExecutionTaskType>,
    pub title: String,
    pub description: Option<String>,
    pub priority: Option<TaskPriority>,
    pub tags: Option<Vec<String>>,
    pub assignee: Option<TaskAssignee>,
    pub due_date: Option<DateTime<Utc>>,
    pub estimated_duration: Option<u32>,
    pub execution: Option<ExecutionConfig>,
    pub column_id: Option<String>,
    pub story_points: Option<u32>,
    pub milestone: Option<String>,
    pub dependencies: Option<Vec<TaskDependency>>,
    pub schedule: Option<TaskSchedule>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

/// Update task request
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdateTaskRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<TaskStatus>,
    pub priority: Option<TaskPriority>,
    pub tags: Option<Vec<String>>,
    pub assignee: Option<TaskAssignee>,
    pub due_date: Option<DateTime<Utc>>,
    pub estimated_duration: Option<u32>,
    pub execution: Option<ExecutionConfig>,
    pub column_id: Option<String>,
    pub story_points: Option<u32>,
    pub milestone: Option<String>,
    pub progress: Option<u8>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

/// Dependency graph node for visualization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyGraphNode {
    pub id: String,
    pub title: String,
    pub status: TaskStatus,
    pub dependencies: Vec<String>,
    pub dependents: Vec<String>,
}

/// Dependency graph for visualization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyGraph {
    pub nodes: Vec<DependencyGraphNode>,
    pub has_cycles: bool,
    pub cycles: Option<Vec<Vec<String>>>,
}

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
