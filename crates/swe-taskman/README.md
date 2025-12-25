# swe-taskman

Task Management System for SWE Studio - a unified solution for managing both execution tasks (tests, builds, scripts) and project tasks (kanban items).

## Overview

The `swe-taskman` crate provides comprehensive task management capabilities including:

- **Priority-based Queue Management** - Concurrent task execution with configurable limits
- **Cron-based Scheduling** - Time-based task scheduling with recurring patterns
- **Dependency Graph** - Task dependencies with cycle detection and topological ordering
- **Real-time Event Streaming** - Live output and progress updates

## Architecture

This crate follows the SEA (Stratified Encapsulation Architecture) pattern:

```
swe-taskman/
├── taskman-common/     # Shared types, errors, constants
├── taskman-spi/        # Service Provider Interface (traits for providers)
├── taskman-api/        # Consumer API traits
├── taskman-core/       # Default implementations
└── taskman/            # Facade crate (re-exports all public API)
```

## Quick Start

Add to your `Cargo.toml`:

```toml
[dependencies]
taskman = { path = "crates/swe-taskman/taskman" }
```

### Basic Usage

```rust
use taskman::{DefaultTaskManager, CreateTaskRequest, TaskCategory, TaskManager};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create the task manager
    let manager = DefaultTaskManager::new();

    // Create a new task
    let request = CreateTaskRequest {
        category: TaskCategory::Project,
        title: "Implement feature X".to_string(),
        description: Some("Add new functionality".to_string()),
        priority: Some(taskman::TaskPriority::High),
        ..Default::default()
    };

    let task = manager.create_task(request).await?;
    println!("Created task: {}", task.id);

    Ok(())
}
```

## Core Components

### Task Types

```rust
pub enum TaskCategory {
    /// Execution tasks: tests, builds, scripts, commands
    Execution,
    /// Project tasks: kanban items, user stories, bugs
    Project,
}

pub enum TaskStatus {
    Pending,    // Not yet started
    Queued,     // In queue, waiting to execute
    Scheduled,  // Has schedule, not yet triggered
    Blocked,    // Waiting for dependencies
    Running,    // Currently executing
    Paused,     // Execution paused (project tasks)
    Review,     // Needs review (project tasks)
    Completed,  // Successfully completed
    Failed,     // Execution failed
    Cancelled,  // Manually cancelled
}

pub enum TaskPriority {
    Low = 0,
    Medium = 1,
    High = 2,
    Urgent = 3,
    Critical = 4,
}
```

### Queue Management

```rust
use taskman::{DefaultTaskManager, TaskManager, TaskPriority};

// Enqueue a task with priority
let position = manager.enqueue_task(&task.id, Some(TaskPriority::High)).await?;

// Get queue status
let queue = manager.get_queue().await?;
let config = manager.get_queue_config().await?;
println!("Queue has {} tasks, max concurrent: {}", queue.len(), config.max_concurrent);

// Reorder queue
manager.reorder_queue(vec!["task-3".into(), "task-1".into(), "task-2".into()]).await?;
```

### Scheduling

```rust
use taskman::{DefaultTaskManager, TaskManager, TaskSchedule, ScheduleType};

// Schedule a recurring task
let schedule = TaskSchedule {
    schedule_type: ScheduleType::Recurring,
    cron: Some("0 0 * * *".to_string()), // Daily at midnight
    enabled: true,
    ..Default::default()
};

manager.schedule_task(&task.id, schedule).await?;

// Get upcoming runs
let next_runs = manager.get_next_runs(5).await?;
for (task_id, run_time) in next_runs {
    println!("Task {} scheduled for {}", task_id, run_time);
}
```

### Dependencies

```rust
use taskman::{DefaultTaskManager, TaskManager, TaskDependency, DependencyType, DependencyCondition};

// Add a dependency (task B depends on task A)
let dependency = TaskDependency {
    task_id: "task-a".to_string(),
    dependency_type: DependencyType::Hard,
    condition: DependencyCondition::Success,
};

manager.add_dependency("task-b", dependency).await?;

// Check if task is ready
let is_ready = manager.is_ready("task-b").await?;

// Get execution order
let order = manager.get_execution_order(vec!["task-a".into(), "task-b".into()]).await?;
```

### Execution with Event Streaming

```rust
use taskman::{DefaultTaskManager, TaskManager, TaskEvent};
use futures::StreamExt;

// Run a task and handle events
let (run_id, mut stream) = manager.run_task(&task.id).await?;

while let Some(event) = stream.next().await {
    match event {
        TaskEvent::Output(output) => {
            println!("[{}] {}", output.stream, output.line);
        }
        TaskEvent::Progress(status) => {
            println!("Progress: {}%", status.progress.unwrap_or(0));
        }
        TaskEvent::Complete(status) => {
            println!("Task completed with status: {:?}", status.status);
            break;
        }
        TaskEvent::Error { task_id, error } => {
            eprintln!("Task {} error: {}", task_id, error);
            break;
        }
    }
}
```

## Configuration

### Queue Configuration

```rust
pub struct QueueConfig {
    /// Maximum number of concurrent tasks (default: 4)
    pub max_concurrent: usize,
    /// Default priority for new tasks (default: Medium)
    pub default_priority: TaskPriority,
    /// Whether to auto-start tasks when added to queue (default: true)
    pub auto_start: bool,
}
```

### Execution Configuration

```rust
pub struct ExecutionConfig {
    pub command: String,
    pub args: Option<Vec<String>>,
    pub cwd: Option<String>,
    pub env: Option<HashMap<String, String>>,
    pub timeout: Option<u64>,      // milliseconds
    pub retries: Option<u32>,
    pub retry_delay: Option<u64>,  // milliseconds
}
```

## Testing

Run the test suite:

```bash
cargo test -p taskman-core
cargo test -p taskman-common
cargo test -p taskman-api
```

## Integration with Tauri

The task management system is exposed to the frontend via Tauri commands:

```typescript
// Frontend usage
import { invoke } from '@tauri-apps/api/core';

// Create a task
const task = await invoke('task_create', { request: { ... } });

// Run a task (events are emitted via Tauri events)
const runId = await invoke('task_run', { id: taskId });

// Listen for events
listen('task-output', (event) => console.log(event.payload));
listen('task-complete', (event) => console.log('Done!', event.payload));
```

See `gui/backend/src/commands/tasks/mod.rs` for the full list of available commands.

## License

Proprietary - Software Engineering Lab Pty Ltd
