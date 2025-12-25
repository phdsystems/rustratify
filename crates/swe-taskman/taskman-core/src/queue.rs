//! Queue manager implementation with priority and concurrency control
//!
//! This module provides a priority-based task queue that respects concurrency limits.
//! Tasks are ordered by priority (higher first) and then by queue position (FIFO within priority).

use async_trait::async_trait;
use parking_lot::RwLock;
use std::collections::{BinaryHeap, HashMap};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use taskman_api::QueueManager;
use taskman_common::*;
use tokio::sync::Semaphore;

/// Entry in the priority queue
#[derive(Clone)]
struct QueueEntry {
    task: Task,
    priority: TaskPriority,
    position: i32,
}

impl PartialEq for QueueEntry {
    fn eq(&self, other: &Self) -> bool {
        self.task.id == other.task.id
    }
}

impl Eq for QueueEntry {}

impl PartialOrd for QueueEntry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for QueueEntry {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Higher priority comes first
        match self.priority.cmp(&other.priority) {
            std::cmp::Ordering::Equal => {
                // Lower position (earlier in queue) comes first
                other.position.cmp(&self.position)
            }
            other_cmp => other_cmp,
        }
    }
}

/// Default queue manager implementation
pub struct DefaultQueueManager {
    /// Priority queue for pending tasks
    pending: Arc<RwLock<BinaryHeap<QueueEntry>>>,
    /// Map of task ID to queue entry for O(1) lookup
    task_map: Arc<RwLock<HashMap<String, QueueEntry>>>,
    /// Running tasks
    running: Arc<RwLock<HashMap<String, Task>>>,
    /// Configuration
    config: Arc<RwLock<QueueConfig>>,
    /// Semaphore for concurrency control
    semaphore: Arc<Semaphore>,
    /// Active task count
    active_count: Arc<AtomicUsize>,
    /// Next queue position counter
    next_position: Arc<AtomicUsize>,
}

impl DefaultQueueManager {
    pub fn new(config: QueueConfig) -> Self {
        let max_concurrent = config.max_concurrent;
        Self {
            pending: Arc::new(RwLock::new(BinaryHeap::new())),
            task_map: Arc::new(RwLock::new(HashMap::new())),
            running: Arc::new(RwLock::new(HashMap::new())),
            config: Arc::new(RwLock::new(config)),
            semaphore: Arc::new(Semaphore::new(max_concurrent)),
            active_count: Arc::new(AtomicUsize::new(0)),
            next_position: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Acquire a permit from the semaphore (blocks if at capacity)
    pub async fn acquire_permit(&self) -> Result<tokio::sync::OwnedSemaphorePermit, TaskError> {
        self.semaphore
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| TaskError::Internal("Semaphore closed".to_string()))
    }

    /// Try to acquire a permit without blocking
    pub fn try_acquire_permit(&self) -> Option<tokio::sync::OwnedSemaphorePermit> {
        self.semaphore.clone().try_acquire_owned().ok()
    }

    /// Mark a task as running (internal use)
    pub fn mark_running(&self, task: Task) {
        let mut running = self.running.write();
        running.insert(task.id.clone(), task);
        self.active_count.fetch_add(1, Ordering::SeqCst);
    }

    /// Mark a task as completed (internal use)
    pub fn mark_completed(&self, task_id: &str) {
        let mut running = self.running.write();
        if running.remove(task_id).is_some() {
            self.active_count.fetch_sub(1, Ordering::SeqCst);
        }
    }

    /// Get the next position for a new queue entry
    fn get_next_position(&self) -> i32 {
        self.next_position.fetch_add(1, Ordering::SeqCst) as i32
    }
}

#[async_trait]
impl QueueManager for DefaultQueueManager {
    async fn enqueue(&self, mut task: Task, priority: Option<TaskPriority>) -> TaskResult<i32> {
        // Check if already in queue
        {
            let task_map = self.task_map.read();
            if task_map.contains_key(&task.id) {
                return Err(TaskError::AlreadyQueued);
            }
        }

        let effective_priority = priority.unwrap_or(task.priority);
        let position = self.get_next_position();

        // Update task status and queue position
        task.status = TaskStatus::Queued;
        task.queue_position = Some(position);
        task.priority = effective_priority;

        let entry = QueueEntry {
            task: task.clone(),
            priority: effective_priority,
            position,
        };

        // Add to queue and map
        {
            let mut pending = self.pending.write();
            let mut task_map = self.task_map.write();
            pending.push(entry.clone());
            task_map.insert(task.id.clone(), entry);
        }

        Ok(position)
    }

    async fn dequeue(&self, id: &str) -> TaskResult<Option<Task>> {
        let mut task_map = self.task_map.write();
        let mut pending = self.pending.write();

        if let Some(entry) = task_map.remove(id) {
            // Rebuild the heap without this task
            let entries: Vec<QueueEntry> = pending
                .drain()
                .filter(|e| e.task.id != id)
                .collect();
            *pending = BinaryHeap::from(entries);

            let mut task = entry.task;
            task.status = TaskStatus::Pending;
            task.queue_position = None;
            return Ok(Some(task));
        }

        Ok(None)
    }

    async fn peek(&self) -> TaskResult<Option<Task>> {
        let pending = self.pending.read();
        Ok(pending.peek().map(|e| e.task.clone()))
    }

    async fn get_all(&self) -> TaskResult<Vec<Task>> {
        let pending = self.pending.read();
        let running = self.running.read();

        let mut tasks: Vec<Task> = running.values().cloned().collect();
        tasks.extend(pending.iter().map(|e| e.task.clone()));

        // Sort by queue position
        tasks.sort_by(|a, b| a.queue_position.cmp(&b.queue_position));
        Ok(tasks)
    }

    async fn reorder(&self, positions: Vec<(String, i32)>) -> TaskResult<()> {
        let mut task_map = self.task_map.write();
        let mut pending = self.pending.write();

        // Update positions in the map
        for (id, new_position) in &positions {
            if let Some(entry) = task_map.get_mut(id) {
                entry.position = *new_position;
                entry.task.queue_position = Some(*new_position);
            }
        }

        // Rebuild the heap
        let entries: Vec<QueueEntry> = task_map.values().cloned().collect();
        *pending = BinaryHeap::from(entries);

        Ok(())
    }

    async fn get_running(&self) -> TaskResult<Vec<Task>> {
        let running = self.running.read();
        Ok(running.values().cloned().collect())
    }

    async fn get_pending(&self) -> TaskResult<Vec<Task>> {
        let pending = self.pending.read();
        let mut tasks: Vec<Task> = pending.iter().map(|e| e.task.clone()).collect();
        tasks.sort_by(|a, b| {
            // Sort by priority (descending) then position (ascending)
            match b.priority.cmp(&a.priority) {
                std::cmp::Ordering::Equal => a.queue_position.cmp(&b.queue_position),
                other => other,
            }
        });
        Ok(tasks)
    }

    fn is_full(&self) -> bool {
        self.active_count.load(Ordering::SeqCst) >= self.config.read().max_concurrent
    }

    fn active_count(&self) -> usize {
        self.active_count.load(Ordering::SeqCst)
    }

    fn config(&self) -> &QueueConfig {
        // Return a reference - this is a bit tricky with RwLock
        // For now, we'll leak a reference (not ideal, but safe for config)
        // In production, consider returning a clone instead
        unsafe { &*self.config.data_ptr() }
    }

    async fn set_config(&self, config: QueueConfig) -> TaskResult<()> {
        let old_max = {
            let old_config = self.config.read();
            old_config.max_concurrent
        };

        // Update semaphore permits if max_concurrent changed
        if config.max_concurrent != old_max {
            // This is a simplified approach - in production, you'd want
            // a more sophisticated semaphore that can be resized
            tracing::warn!(
                "Changing max_concurrent from {} to {} - existing permits not adjusted",
                old_max,
                config.max_concurrent
            );
        }

        let mut cfg = self.config.write();
        *cfg = config;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_enqueue_dequeue() {
        let queue = DefaultQueueManager::new(QueueConfig::default());
        let task = Task::new_project("task-1".to_string(), "Test Task".to_string());

        let position = queue.enqueue(task.clone(), None).await.unwrap();
        assert_eq!(position, 0);

        let dequeued = queue.dequeue("task-1").await.unwrap();
        assert!(dequeued.is_some());
        assert_eq!(dequeued.unwrap().id, "task-1");
    }

    #[tokio::test]
    async fn test_priority_ordering() {
        let queue = DefaultQueueManager::new(QueueConfig::default());

        let low_task = Task::new_project("low".to_string(), "Low Priority".to_string());
        let high_task = Task::new_project("high".to_string(), "High Priority".to_string());

        queue.enqueue(low_task, Some(TaskPriority::Low)).await.unwrap();
        queue.enqueue(high_task, Some(TaskPriority::High)).await.unwrap();

        // High priority should come first
        let first = queue.peek().await.unwrap().unwrap();
        assert_eq!(first.id, "high");
    }

    #[tokio::test]
    async fn test_fifo_within_priority() {
        let queue = DefaultQueueManager::new(QueueConfig::default());

        let task1 = Task::new_project("task-1".to_string(), "First".to_string());
        let task2 = Task::new_project("task-2".to_string(), "Second".to_string());

        queue.enqueue(task1, Some(TaskPriority::Medium)).await.unwrap();
        queue.enqueue(task2, Some(TaskPriority::Medium)).await.unwrap();

        // First in should come first (same priority)
        let first = queue.peek().await.unwrap().unwrap();
        assert_eq!(first.id, "task-1");
    }

    #[tokio::test]
    async fn test_is_full() {
        let config = QueueConfig {
            max_concurrent: 2,
            ..Default::default()
        };
        let queue = DefaultQueueManager::new(config);

        assert!(!queue.is_full());

        // Mark two tasks as running
        let task1 = Task::new_project("task-1".to_string(), "Task 1".to_string());
        let task2 = Task::new_project("task-2".to_string(), "Task 2".to_string());

        queue.mark_running(task1);
        assert!(!queue.is_full());

        queue.mark_running(task2);
        assert!(queue.is_full());

        queue.mark_completed("task-1");
        assert!(!queue.is_full());
    }
}
