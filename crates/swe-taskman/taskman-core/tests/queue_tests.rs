//! Queue Manager Unit Tests
//!
//! Comprehensive tests for the DefaultQueueManager implementation.

use taskman_api::QueueManager;
use taskman_common::*;
use taskman_core::DefaultQueueManager;

/// Helper to create a test task
fn create_test_task(id: &str, title: &str) -> Task {
    Task::new_project(id.to_string(), title.to_string())
}

fn create_execution_task(id: &str, command: &str) -> Task {
    let execution = ExecutionConfig {
        command: command.to_string(),
        args: None,
        cwd: None,
        env: None,
        timeout: None,
        retries: None,
        retry_delay: None,
    };
    Task::new_execution(id.to_string(), format!("Run {}", command), execution)
}

mod enqueue_dequeue {
    use super::*;

    #[tokio::test]
    async fn test_enqueue_returns_position() {
        let queue = DefaultQueueManager::new(QueueConfig::default());
        let task = create_test_task("task-1", "Test Task");

        let position = queue.enqueue(task, None).await.unwrap();
        assert_eq!(position, 0);
    }

    #[tokio::test]
    async fn test_enqueue_multiple_returns_incremental_positions() {
        let queue = DefaultQueueManager::new(QueueConfig::default());

        for i in 0..5 {
            let task = create_test_task(&format!("task-{}", i), &format!("Task {}", i));
            let position = queue.enqueue(task, None).await.unwrap();
            assert_eq!(position, i);
        }
    }

    #[tokio::test]
    async fn test_dequeue_returns_task() {
        let queue = DefaultQueueManager::new(QueueConfig::default());
        let task = create_test_task("task-1", "Test Task");

        queue.enqueue(task.clone(), None).await.unwrap();
        let dequeued = queue.dequeue("task-1").await.unwrap();

        assert!(dequeued.is_some());
        assert_eq!(dequeued.unwrap().id, "task-1");
    }

    #[tokio::test]
    async fn test_dequeue_nonexistent_returns_none() {
        let queue = DefaultQueueManager::new(QueueConfig::default());

        let result = queue.dequeue("nonexistent").await.unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn test_dequeue_removes_from_queue() {
        let queue = DefaultQueueManager::new(QueueConfig::default());
        let task = create_test_task("task-1", "Test Task");

        queue.enqueue(task, None).await.unwrap();
        queue.dequeue("task-1").await.unwrap();

        let all = queue.get_all().await.unwrap();
        assert!(all.is_empty());
    }
}

mod priority_ordering {
    use super::*;

    #[tokio::test]
    async fn test_higher_priority_comes_first() {
        let queue = DefaultQueueManager::new(QueueConfig::default());

        let low = create_test_task("low", "Low Priority");
        let high = create_test_task("high", "High Priority");

        queue.enqueue(low, Some(TaskPriority::Low)).await.unwrap();
        queue.enqueue(high, Some(TaskPriority::High)).await.unwrap();

        let first = queue.peek().await.unwrap().unwrap();
        assert_eq!(first.id, "high");
    }

    #[tokio::test]
    async fn test_all_priority_levels() {
        let queue = DefaultQueueManager::new(QueueConfig::default());

        // Enqueue in random order
        queue
            .enqueue(create_test_task("medium", "Medium"), Some(TaskPriority::Medium))
            .await
            .unwrap();
        queue
            .enqueue(create_test_task("critical", "Critical"), Some(TaskPriority::Critical))
            .await
            .unwrap();
        queue
            .enqueue(create_test_task("low", "Low"), Some(TaskPriority::Low))
            .await
            .unwrap();
        queue
            .enqueue(create_test_task("urgent", "Urgent"), Some(TaskPriority::Urgent))
            .await
            .unwrap();
        queue
            .enqueue(create_test_task("high", "High"), Some(TaskPriority::High))
            .await
            .unwrap();

        // Should come out in priority order
        let expected_order = ["critical", "urgent", "high", "medium", "low"];
        let pending = queue.get_pending().await.unwrap();

        for (i, expected_id) in expected_order.iter().enumerate() {
            assert_eq!(pending[i].id, *expected_id, "Wrong order at position {}", i);
        }
    }

    #[tokio::test]
    async fn test_fifo_within_same_priority() {
        let queue = DefaultQueueManager::new(QueueConfig::default());

        for i in 0..5 {
            let task = create_test_task(&format!("task-{}", i), &format!("Task {}", i));
            queue.enqueue(task, Some(TaskPriority::Medium)).await.unwrap();
        }

        let pending = queue.get_pending().await.unwrap();

        // Same priority should maintain insertion order
        for i in 0..5 {
            assert_eq!(pending[i].id, format!("task-{}", i));
        }
    }

    #[tokio::test]
    async fn test_priority_override() {
        let queue = DefaultQueueManager::new(QueueConfig::default());

        // Create a low priority task
        let mut task = create_test_task("task-1", "Task");
        task.priority = TaskPriority::Low;

        // Enqueue with high priority override
        queue.enqueue(task, Some(TaskPriority::High)).await.unwrap();

        let peeked = queue.peek().await.unwrap().unwrap();
        assert_eq!(peeked.priority, TaskPriority::High);
    }
}

mod concurrency_control {
    use super::*;

    #[tokio::test]
    async fn test_is_full_respects_max_concurrent() {
        let config = QueueConfig {
            max_concurrent: 2,
            ..Default::default()
        };
        let queue = DefaultQueueManager::new(config);

        assert!(!queue.is_full());
        assert_eq!(queue.active_count(), 0);

        // Mark first task as running
        queue.mark_running(create_test_task("task-1", "Task 1"));
        assert!(!queue.is_full());
        assert_eq!(queue.active_count(), 1);

        // Mark second task as running - now full
        queue.mark_running(create_test_task("task-2", "Task 2"));
        assert!(queue.is_full());
        assert_eq!(queue.active_count(), 2);
    }

    #[tokio::test]
    async fn test_mark_completed_frees_slot() {
        let config = QueueConfig {
            max_concurrent: 1,
            ..Default::default()
        };
        let queue = DefaultQueueManager::new(config);

        queue.mark_running(create_test_task("task-1", "Task 1"));
        assert!(queue.is_full());

        queue.mark_completed("task-1");
        assert!(!queue.is_full());
        assert_eq!(queue.active_count(), 0);
    }

    #[tokio::test]
    async fn test_get_running_tasks() {
        let queue = DefaultQueueManager::new(QueueConfig::default());

        queue.mark_running(create_test_task("task-1", "Task 1"));
        queue.mark_running(create_test_task("task-2", "Task 2"));

        let running = queue.get_running().await.unwrap();
        assert_eq!(running.len(), 2);

        let ids: Vec<&str> = running.iter().map(|t| t.id.as_str()).collect();
        assert!(ids.contains(&"task-1"));
        assert!(ids.contains(&"task-2"));
    }
}

mod configuration {
    use super::*;

    #[tokio::test]
    async fn test_default_config() {
        let queue = DefaultQueueManager::new(QueueConfig::default());
        let config = queue.config();

        assert_eq!(config.max_concurrent, 4);
        assert_eq!(config.default_priority, TaskPriority::Medium);
        assert!(config.auto_start);
    }

    #[tokio::test]
    async fn test_custom_config() {
        let config = QueueConfig {
            max_concurrent: 8,
            default_priority: TaskPriority::High,
            auto_start: false,
        };
        let queue = DefaultQueueManager::new(config);

        let retrieved = queue.config();
        assert_eq!(retrieved.max_concurrent, 8);
        assert_eq!(retrieved.default_priority, TaskPriority::High);
        assert!(!retrieved.auto_start);
    }

    #[tokio::test]
    async fn test_set_config() {
        let queue = DefaultQueueManager::new(QueueConfig::default());

        let new_config = QueueConfig {
            max_concurrent: 16,
            default_priority: TaskPriority::Low,
            auto_start: true,
        };

        queue.set_config(new_config).await.unwrap();

        let config = queue.config();
        assert_eq!(config.max_concurrent, 16);
        assert_eq!(config.default_priority, TaskPriority::Low);
    }
}

mod reordering {
    use super::*;

    #[tokio::test]
    async fn test_reorder_queue() {
        let queue = DefaultQueueManager::new(QueueConfig::default());

        // Enqueue tasks
        for i in 0..4 {
            let task = create_test_task(&format!("task-{}", i), &format!("Task {}", i));
            queue.enqueue(task, Some(TaskPriority::Medium)).await.unwrap();
        }

        // Reorder: 3, 1, 2, 0
        queue
            .reorder(vec![
                ("task-3".to_string(), 0),
                ("task-1".to_string(), 1),
                ("task-2".to_string(), 2),
                ("task-0".to_string(), 3),
            ])
            .await
            .unwrap();

        let pending = queue.get_pending().await.unwrap();
        assert_eq!(pending[0].id, "task-3");
        assert_eq!(pending[1].id, "task-1");
        assert_eq!(pending[2].id, "task-2");
        assert_eq!(pending[3].id, "task-0");
    }

    #[tokio::test]
    async fn test_reorder_preserves_priority() {
        let queue = DefaultQueueManager::new(QueueConfig::default());

        // Enqueue with different priorities
        queue
            .enqueue(create_test_task("low", "Low"), Some(TaskPriority::Low))
            .await
            .unwrap();
        queue
            .enqueue(create_test_task("high", "High"), Some(TaskPriority::High))
            .await
            .unwrap();

        // Reorder - try to put low first
        queue
            .reorder(vec![
                ("low".to_string(), 0),
                ("high".to_string(), 1),
            ])
            .await
            .unwrap();

        // High priority should still come first due to priority
        let pending = queue.get_pending().await.unwrap();
        assert_eq!(pending[0].id, "high");
    }
}

mod edge_cases {
    use super::*;

    #[tokio::test]
    async fn test_empty_queue_peek() {
        let queue = DefaultQueueManager::new(QueueConfig::default());
        let result = queue.peek().await.unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn test_empty_queue_get_all() {
        let queue = DefaultQueueManager::new(QueueConfig::default());
        let all = queue.get_all().await.unwrap();
        assert!(all.is_empty());
    }

    #[tokio::test]
    async fn test_mark_completed_nonexistent() {
        let queue = DefaultQueueManager::new(QueueConfig::default());
        // Should not panic
        queue.mark_completed("nonexistent");
        assert_eq!(queue.active_count(), 0);
    }

    #[tokio::test]
    async fn test_large_queue() {
        let queue = DefaultQueueManager::new(QueueConfig::default());

        // Enqueue 1000 tasks
        for i in 0..1000 {
            let task = create_test_task(&format!("task-{}", i), &format!("Task {}", i));
            queue.enqueue(task, None).await.unwrap();
        }

        let all = queue.get_all().await.unwrap();
        assert_eq!(all.len(), 1000);
    }
}
