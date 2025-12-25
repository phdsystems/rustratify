//! Default Task Manager implementation
//!
//! This module provides the main TaskManager implementation that coordinates
//! all the other components: storage, queue, scheduler, executor, and dependencies.

use async_trait::async_trait;
use chrono::Utc;
use std::sync::Arc;
use taskman_api::{DependencyManager, QueueManager, Scheduler, TaskEventStream, TaskManager};
use taskman_common::*;
use taskman_spi::TaskStorageProvider;
use uuid::Uuid;

use crate::dependency::DefaultDependencyManager;
use crate::executor::DefaultTaskExecutor;
use crate::queue::DefaultQueueManager;
use crate::scheduler::DefaultScheduler;
use crate::storage::InMemoryStorage;

/// Default task manager implementation
pub struct DefaultTaskManager {
    storage: Arc<dyn TaskStorageProvider>,
    queue: Arc<DefaultQueueManager>,
    scheduler: Arc<DefaultScheduler>,
    executor: Arc<DefaultTaskExecutor>,
    dependency: Arc<DefaultDependencyManager>,
}

impl DefaultTaskManager {
    pub fn new() -> Self {
        let storage: Arc<dyn TaskStorageProvider> = Arc::new(InMemoryStorage::new());
        let queue = Arc::new(DefaultQueueManager::new(QueueConfig::default()));
        let scheduler = Arc::new(DefaultScheduler::new());
        let executor = Arc::new(DefaultTaskExecutor::new());
        let dependency = Arc::new(DefaultDependencyManager::new());

        Self {
            storage,
            queue,
            scheduler,
            executor,
            dependency,
        }
    }

    pub fn with_config(config: QueueConfig) -> Self {
        let storage: Arc<dyn TaskStorageProvider> = Arc::new(InMemoryStorage::new());
        let queue = Arc::new(DefaultQueueManager::new(config));
        let scheduler = Arc::new(DefaultScheduler::new());
        let executor = Arc::new(DefaultTaskExecutor::new());
        let dependency = Arc::new(DefaultDependencyManager::new());

        Self {
            storage,
            queue,
            scheduler,
            executor,
            dependency,
        }
    }

    pub fn with_storage(storage: Arc<dyn TaskStorageProvider>) -> Self {
        let queue = Arc::new(DefaultQueueManager::new(QueueConfig::default()));
        let scheduler = Arc::new(DefaultScheduler::new());
        let executor = Arc::new(DefaultTaskExecutor::new());
        let dependency = Arc::new(DefaultDependencyManager::new());

        Self {
            storage,
            queue,
            scheduler,
            executor,
            dependency,
        }
    }

    pub fn with_storage_and_config(
        storage: Arc<dyn TaskStorageProvider>,
        config: QueueConfig,
    ) -> Self {
        let queue = Arc::new(DefaultQueueManager::new(config));
        let scheduler = Arc::new(DefaultScheduler::new());
        let executor = Arc::new(DefaultTaskExecutor::new());
        let dependency = Arc::new(DefaultDependencyManager::new());

        Self {
            storage,
            queue,
            scheduler,
            executor,
            dependency,
        }
    }

    /// Start the scheduler background task
    pub async fn start_scheduler(&self) -> TaskResult<()> {
        self.scheduler.start().await
    }

    /// Stop the scheduler background task
    pub async fn stop_scheduler(&self) -> TaskResult<()> {
        self.scheduler.stop().await
    }
}

impl Default for DefaultTaskManager {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl TaskManager for DefaultTaskManager {
    // ==================== CRUD Operations ====================

    async fn create_task(&self, request: CreateTaskRequest) -> TaskResult<Task> {
        let now = Utc::now();
        let id = Uuid::new_v4().to_string();

        let task = Task {
            id,
            category: request.category,
            task_type: request.task_type,
            title: request.title,
            description: request.description,
            status: TaskStatus::Pending,
            priority: request.priority.unwrap_or_default(),
            tags: request.tags,
            assignee: request.assignee,
            created_by: None,
            created_at: now,
            updated_at: now,
            started_at: None,
            completed_at: None,
            due_date: request.due_date,
            estimated_duration: request.estimated_duration,
            queue_position: None,
            schedule: None,
            dependencies: None,
            dependents: None,
            execution: request.execution,
            run_id: None,
            exit_code: None,
            column_id: request.column_id.or(Some("backlog".to_string())),
            story_points: request.story_points,
            milestone: request.milestone,
            progress: None,
            metadata: request.metadata,
        };

        // Save to storage
        self.storage.save(&task).await?;

        // Add dependencies if specified
        if let Some(deps) = request.dependencies {
            for dep in deps {
                self.dependency.add_dependency(&task.id, dep).await?;
            }
        }

        // Set up schedule if specified
        if let Some(schedule) = request.schedule {
            self.scheduler.schedule(&task.id, schedule).await?;
        }

        Ok(task)
    }

    async fn get_task(&self, id: &str) -> TaskResult<Option<Task>> {
        self.storage.load(id).await
    }

    async fn update_task(&self, id: &str, update: UpdateTaskRequest) -> TaskResult<Task> {
        let mut task = self
            .storage
            .load(id)
            .await?
            .ok_or_else(|| TaskError::NotFound(id.to_string()))?;

        // Apply updates
        if let Some(title) = update.title {
            task.title = title;
        }
        if let Some(description) = update.description {
            task.description = Some(description);
        }
        if let Some(status) = update.status {
            task.status = status;
        }
        if let Some(priority) = update.priority {
            task.priority = priority;
        }
        if let Some(tags) = update.tags {
            task.tags = Some(tags);
        }
        if let Some(assignee) = update.assignee {
            task.assignee = Some(assignee);
        }
        if let Some(due_date) = update.due_date {
            task.due_date = Some(due_date);
        }
        if let Some(estimated_duration) = update.estimated_duration {
            task.estimated_duration = Some(estimated_duration);
        }
        if let Some(execution) = update.execution {
            task.execution = Some(execution);
        }
        if let Some(column_id) = update.column_id {
            task.column_id = Some(column_id);
        }
        if let Some(story_points) = update.story_points {
            task.story_points = Some(story_points);
        }
        if let Some(milestone) = update.milestone {
            task.milestone = Some(milestone);
        }
        if let Some(progress) = update.progress {
            task.progress = Some(progress);
        }
        if let Some(metadata) = update.metadata {
            task.metadata = Some(metadata);
        }

        task.updated_at = Utc::now();

        self.storage.save(&task).await?;
        Ok(task)
    }

    async fn delete_task(&self, id: &str) -> TaskResult<()> {
        // Remove from queue if present
        let _ = self.queue.dequeue(id).await;

        // Remove schedule if present
        let _ = self.scheduler.unschedule(id).await;

        // Delete from storage
        self.storage.delete(id).await
    }

    async fn list_tasks(&self, filter: TaskFilter, sort: TaskSort) -> TaskResult<Vec<Task>> {
        self.storage.list(&filter, &sort).await
    }

    // ==================== Execution Control ====================

    async fn run_task(&self, id: &str) -> TaskResult<(u32, TaskEventStream)> {
        let mut task = self
            .storage
            .load(id)
            .await?
            .ok_or_else(|| TaskError::NotFound(id.to_string()))?;

        // Check dependencies
        if self.dependency.is_blocked(id).await? {
            return Err(TaskError::TaskBlocked(id.to_string()));
        }

        // Update task status
        task.status = TaskStatus::Running;
        task.started_at = Some(Utc::now());
        task.updated_at = Utc::now();
        self.storage.save(&task).await?;

        // Execute the task
        self.executor.execute(&task).await
    }

    async fn cancel_task(&self, id: &str) -> TaskResult<()> {
        self.executor.cancel(id).await?;

        // Update task status
        let mut task = self
            .storage
            .load(id)
            .await?
            .ok_or_else(|| TaskError::NotFound(id.to_string()))?;

        task.status = TaskStatus::Cancelled;
        task.updated_at = Utc::now();
        self.storage.save(&task).await?;

        Ok(())
    }

    async fn pause_task(&self, id: &str) -> TaskResult<()> {
        let mut task = self
            .storage
            .load(id)
            .await?
            .ok_or_else(|| TaskError::NotFound(id.to_string()))?;

        if task.category != TaskCategory::Project {
            return Err(TaskError::InvalidConfig(
                "Only project tasks can be paused".to_string(),
            ));
        }

        task.status = TaskStatus::Paused;
        task.updated_at = Utc::now();
        self.storage.save(&task).await?;

        Ok(())
    }

    async fn resume_task(&self, id: &str) -> TaskResult<()> {
        let mut task = self
            .storage
            .load(id)
            .await?
            .ok_or_else(|| TaskError::NotFound(id.to_string()))?;

        if task.status != TaskStatus::Paused {
            return Err(TaskError::InvalidConfig("Task is not paused".to_string()));
        }

        task.status = TaskStatus::Running;
        task.updated_at = Utc::now();
        self.storage.save(&task).await?;

        Ok(())
    }

    async fn retry_task(&self, id: &str) -> TaskResult<(u32, TaskEventStream)> {
        let mut task = self
            .storage
            .load(id)
            .await?
            .ok_or_else(|| TaskError::NotFound(id.to_string()))?;

        if task.status != TaskStatus::Failed {
            return Err(TaskError::InvalidConfig(
                "Can only retry failed tasks".to_string(),
            ));
        }

        task.status = TaskStatus::Pending;
        task.exit_code = None;
        task.updated_at = Utc::now();
        self.storage.save(&task).await?;

        self.run_task(id).await
    }

    // ==================== Queue Management ====================

    async fn enqueue_task(&self, id: &str, priority: Option<TaskPriority>) -> TaskResult<i32> {
        let task = self
            .storage
            .load(id)
            .await?
            .ok_or_else(|| TaskError::NotFound(id.to_string()))?;

        let position = self.queue.enqueue(task.clone(), priority).await?;

        // Update task in storage
        let mut updated_task = task;
        updated_task.status = TaskStatus::Queued;
        updated_task.queue_position = Some(position);
        updated_task.updated_at = Utc::now();
        self.storage.save(&updated_task).await?;

        Ok(position)
    }

    async fn dequeue_task(&self, id: &str) -> TaskResult<()> {
        if let Some(mut task) = self.queue.dequeue(id).await? {
            task.status = TaskStatus::Pending;
            task.queue_position = None;
            task.updated_at = Utc::now();
            self.storage.save(&task).await?;
        }

        Ok(())
    }

    async fn reorder_queue(&self, task_ids: Vec<String>) -> TaskResult<()> {
        let positions: Vec<(String, i32)> = task_ids
            .into_iter()
            .enumerate()
            .map(|(i, id)| (id, i as i32))
            .collect();

        self.queue.reorder(positions).await
    }

    async fn get_queue(&self) -> TaskResult<Vec<Task>> {
        self.queue.get_all().await
    }

    async fn get_queue_config(&self) -> TaskResult<QueueConfig> {
        Ok(self.queue.config().clone())
    }

    async fn set_queue_config(&self, config: QueueConfig) -> TaskResult<()> {
        self.queue.set_config(config).await
    }

    // ==================== Scheduling ====================

    async fn schedule_task(&self, id: &str, schedule: TaskSchedule) -> TaskResult<()> {
        let mut task = self
            .storage
            .load(id)
            .await?
            .ok_or_else(|| TaskError::NotFound(id.to_string()))?;

        self.scheduler.schedule(id, schedule.clone()).await?;

        task.schedule = Some(schedule);
        task.status = TaskStatus::Scheduled;
        task.updated_at = Utc::now();
        self.storage.save(&task).await?;

        Ok(())
    }

    async fn unschedule_task(&self, id: &str) -> TaskResult<()> {
        self.scheduler.unschedule(id).await?;

        let mut task = self
            .storage
            .load(id)
            .await?
            .ok_or_else(|| TaskError::NotFound(id.to_string()))?;

        task.schedule = None;
        task.status = TaskStatus::Pending;
        task.updated_at = Utc::now();
        self.storage.save(&task).await?;

        Ok(())
    }

    async fn get_scheduled_tasks(&self) -> TaskResult<Vec<Task>> {
        let filter = TaskFilter {
            status: Some(vec![TaskStatus::Scheduled]),
            ..Default::default()
        };
        self.storage.list(&filter, &TaskSort::default()).await
    }

    async fn get_next_runs(
        &self,
        limit: usize,
    ) -> TaskResult<Vec<(String, chrono::DateTime<chrono::Utc>)>> {
        self.scheduler.get_next_runs(limit).await
    }

    async fn trigger_scheduled(&self, id: &str) -> TaskResult<(u32, TaskEventStream)> {
        self.scheduler.trigger(id).await?;
        self.run_task(id).await
    }

    // ==================== Dependency Management ====================

    async fn add_dependency(&self, id: &str, dependency: TaskDependency) -> TaskResult<()> {
        self.dependency.add_dependency(id, dependency.clone()).await?;

        // Update task
        let mut task = self
            .storage
            .load(id)
            .await?
            .ok_or_else(|| TaskError::NotFound(id.to_string()))?;

        let mut deps = task.dependencies.unwrap_or_default();
        deps.push(dependency);
        task.dependencies = Some(deps);
        task.updated_at = Utc::now();

        // Check if task is now blocked
        if self.dependency.is_blocked(id).await? {
            task.status = TaskStatus::Blocked;
        }

        self.storage.save(&task).await?;
        Ok(())
    }

    async fn remove_dependency(&self, id: &str, dependent_id: &str) -> TaskResult<()> {
        self.dependency.remove_dependency(id, dependent_id).await?;

        // Update task
        let mut task = self
            .storage
            .load(id)
            .await?
            .ok_or_else(|| TaskError::NotFound(id.to_string()))?;

        if let Some(ref mut deps) = task.dependencies {
            deps.retain(|d| d.task_id != dependent_id);
        }

        // Check if task is still blocked
        if task.status == TaskStatus::Blocked && !self.dependency.is_blocked(id).await? {
            task.status = TaskStatus::Pending;
        }

        task.updated_at = Utc::now();
        self.storage.save(&task).await?;
        Ok(())
    }

    async fn get_dependency_graph(&self, id: &str) -> TaskResult<DependencyGraph> {
        // Get all related task IDs
        let deps = self.dependency.get_dependencies(id).await?;
        let dependents = self.dependency.get_dependents(id).await?;

        let mut task_ids: Vec<String> = vec![id.to_string()];
        task_ids.extend(deps.iter().map(|d| d.task_id.clone()));
        task_ids.extend(dependents);

        self.dependency.build_graph(task_ids).await
    }

    async fn get_blocked_tasks(&self) -> TaskResult<Vec<Task>> {
        let filter = TaskFilter {
            status: Some(vec![TaskStatus::Blocked]),
            ..Default::default()
        };
        self.storage.list(&filter, &TaskSort::default()).await
    }

    async fn is_ready(&self, id: &str) -> TaskResult<bool> {
        self.dependency.is_ready(id).await
    }

    async fn get_execution_order(&self, task_ids: Vec<String>) -> TaskResult<Vec<String>> {
        self.dependency.get_execution_order(task_ids).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_and_get_task() {
        let manager = DefaultTaskManager::new();

        let request = CreateTaskRequest {
            category: TaskCategory::Project,
            task_type: None,
            title: "Test Task".to_string(),
            description: Some("A test task".to_string()),
            priority: Some(TaskPriority::High),
            tags: Some(vec!["test".to_string()]),
            assignee: None,
            due_date: None,
            estimated_duration: None,
            execution: None,
            column_id: None,
            story_points: None,
            milestone: None,
            dependencies: None,
            schedule: None,
            metadata: None,
        };

        let task = manager.create_task(request).await.unwrap();
        assert!(!task.id.is_empty());
        assert_eq!(task.title, "Test Task");
        assert_eq!(task.priority, TaskPriority::High);

        let loaded = manager.get_task(&task.id).await.unwrap();
        assert!(loaded.is_some());
        assert_eq!(loaded.unwrap().title, "Test Task");
    }

    #[tokio::test]
    async fn test_update_task() {
        let manager = DefaultTaskManager::new();

        let request = CreateTaskRequest {
            category: TaskCategory::Project,
            task_type: None,
            title: "Original Title".to_string(),
            description: None,
            priority: None,
            tags: None,
            assignee: None,
            due_date: None,
            estimated_duration: None,
            execution: None,
            column_id: None,
            story_points: None,
            milestone: None,
            dependencies: None,
            schedule: None,
            metadata: None,
        };

        let task = manager.create_task(request).await.unwrap();

        let update = UpdateTaskRequest {
            title: Some("Updated Title".to_string()),
            priority: Some(TaskPriority::Urgent),
            ..Default::default()
        };

        let updated = manager.update_task(&task.id, update).await.unwrap();
        assert_eq!(updated.title, "Updated Title");
        assert_eq!(updated.priority, TaskPriority::Urgent);
    }

    #[tokio::test]
    async fn test_delete_task() {
        let manager = DefaultTaskManager::new();

        let request = CreateTaskRequest {
            category: TaskCategory::Project,
            task_type: None,
            title: "To Delete".to_string(),
            description: None,
            priority: None,
            tags: None,
            assignee: None,
            due_date: None,
            estimated_duration: None,
            execution: None,
            column_id: None,
            story_points: None,
            milestone: None,
            dependencies: None,
            schedule: None,
            metadata: None,
        };

        let task = manager.create_task(request).await.unwrap();
        manager.delete_task(&task.id).await.unwrap();

        let loaded = manager.get_task(&task.id).await.unwrap();
        assert!(loaded.is_none());
    }

    #[tokio::test]
    async fn test_queue_operations() {
        let manager = DefaultTaskManager::new();

        let request = CreateTaskRequest {
            category: TaskCategory::Execution,
            task_type: Some(ExecutionTaskType::Test),
            title: "Queue Test".to_string(),
            description: None,
            priority: Some(TaskPriority::Medium),
            tags: None,
            assignee: None,
            due_date: None,
            estimated_duration: None,
            execution: Some(ExecutionConfig {
                command: "echo".to_string(),
                args: Some(vec!["test".to_string()]),
                cwd: None,
                env: None,
                timeout: None,
                retries: None,
                retry_delay: None,
            }),
            column_id: None,
            story_points: None,
            milestone: None,
            dependencies: None,
            schedule: None,
            metadata: None,
        };

        let task = manager.create_task(request).await.unwrap();

        // Enqueue
        let position = manager.enqueue_task(&task.id, None).await.unwrap();
        assert_eq!(position, 0);

        // Check queue
        let queue = manager.get_queue().await.unwrap();
        assert_eq!(queue.len(), 1);
        assert_eq!(queue[0].id, task.id);

        // Dequeue
        manager.dequeue_task(&task.id).await.unwrap();
        let queue = manager.get_queue().await.unwrap();
        assert!(queue.is_empty());
    }
}
