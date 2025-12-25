//! Storage Unit Tests
//!
//! Comprehensive tests for the InMemoryStorage implementation.

use taskman_common::*;
use taskman_core::InMemoryStorage;
use taskman_spi::TaskStorageProvider;

/// Helper to create a test task
fn create_test_task(id: &str, title: &str) -> Task {
    Task::new_project(id.to_string(), title.to_string())
}

mod crud_operations {
    use super::*;

    #[tokio::test]
    async fn test_save_and_load() {
        let storage = InMemoryStorage::new();
        let task = create_test_task("task-1", "Test Task");

        storage.save(&task).await.unwrap();
        let loaded = storage.load("task-1").await.unwrap();

        assert!(loaded.is_some());
        let loaded_task = loaded.unwrap();
        assert_eq!(loaded_task.id, "task-1");
        assert_eq!(loaded_task.title, "Test Task");
    }

    #[tokio::test]
    async fn test_load_nonexistent() {
        let storage = InMemoryStorage::new();

        let loaded = storage.load("nonexistent").await.unwrap();
        assert!(loaded.is_none());
    }

    #[tokio::test]
    async fn test_delete() {
        let storage = InMemoryStorage::new();
        let task = create_test_task("task-1", "Test Task");

        storage.save(&task).await.unwrap();
        storage.delete("task-1").await.unwrap();

        let loaded = storage.load("task-1").await.unwrap();
        assert!(loaded.is_none());
    }

    #[tokio::test]
    async fn test_delete_nonexistent() {
        let storage = InMemoryStorage::new();

        // Should not panic
        let result = storage.delete("nonexistent").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_update_existing() {
        let storage = InMemoryStorage::new();
        let mut task = create_test_task("task-1", "Original Title");

        storage.save(&task).await.unwrap();

        // Update the task
        task.title = "Updated Title".to_string();
        storage.save(&task).await.unwrap();

        let loaded = storage.load("task-1").await.unwrap().unwrap();
        assert_eq!(loaded.title, "Updated Title");
    }
}

mod filtering {
    use super::*;

    #[tokio::test]
    async fn test_filter_by_status() {
        let storage = InMemoryStorage::new();

        let mut task1 = create_test_task("task-1", "Task 1");
        task1.status = TaskStatus::Pending;

        let mut task2 = create_test_task("task-2", "Task 2");
        task2.status = TaskStatus::Completed;

        let mut task3 = create_test_task("task-3", "Task 3");
        task3.status = TaskStatus::Pending;

        storage.save(&task1).await.unwrap();
        storage.save(&task2).await.unwrap();
        storage.save(&task3).await.unwrap();

        let filter = TaskFilter {
            status: Some(vec![TaskStatus::Pending]),
            ..Default::default()
        };

        let result = storage.list(&filter, &TaskSort::default()).await.unwrap();
        assert_eq!(result.len(), 2);
        assert!(result.iter().all(|t| t.status == TaskStatus::Pending));
    }

    #[tokio::test]
    async fn test_filter_by_priority() {
        let storage = InMemoryStorage::new();

        let mut low_task = create_test_task("low", "Low Priority");
        low_task.priority = TaskPriority::Low;

        let mut high_task = create_test_task("high", "High Priority");
        high_task.priority = TaskPriority::High;

        storage.save(&low_task).await.unwrap();
        storage.save(&high_task).await.unwrap();

        let filter = TaskFilter {
            priority: Some(vec![TaskPriority::High]),
            ..Default::default()
        };

        let result = storage.list(&filter, &TaskSort::default()).await.unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].id, "high");
    }

    #[tokio::test]
    async fn test_filter_by_category() {
        let storage = InMemoryStorage::new();

        let project_task = Task::new_project("project".to_string(), "Project Task".to_string());
        let exec_task = Task::new_execution(
            "exec".to_string(),
            "Execution Task".to_string(),
            ExecutionConfig {
                command: "echo test".to_string(),
                args: None,
                cwd: None,
                env: None,
                timeout: None,
                retries: None,
                retry_delay: None,
            },
        );

        storage.save(&project_task).await.unwrap();
        storage.save(&exec_task).await.unwrap();

        let filter = TaskFilter {
            category: Some(TaskCategory::Execution),
            ..Default::default()
        };

        let result = storage.list(&filter, &TaskSort::default()).await.unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].category, TaskCategory::Execution);
    }

    #[tokio::test]
    async fn test_filter_by_search() {
        let storage = InMemoryStorage::new();

        let task1 = create_test_task("task-1", "Fix bug in login");
        let task2 = create_test_task("task-2", "Add new feature");
        let task3 = create_test_task("task-3", "Debug login issue");

        storage.save(&task1).await.unwrap();
        storage.save(&task2).await.unwrap();
        storage.save(&task3).await.unwrap();

        let filter = TaskFilter {
            search: Some("login".to_string()),
            ..Default::default()
        };

        let result = storage.list(&filter, &TaskSort::default()).await.unwrap();
        assert_eq!(result.len(), 2);
    }

    #[tokio::test]
    async fn test_filter_by_tags() {
        let storage = InMemoryStorage::new();

        let mut task1 = create_test_task("task-1", "Task 1");
        task1.tags = Some(vec!["frontend".to_string(), "urgent".to_string()]);

        let mut task2 = create_test_task("task-2", "Task 2");
        task2.tags = Some(vec!["backend".to_string()]);

        storage.save(&task1).await.unwrap();
        storage.save(&task2).await.unwrap();

        let filter = TaskFilter {
            tags: Some(vec!["frontend".to_string()]),
            ..Default::default()
        };

        let result = storage.list(&filter, &TaskSort::default()).await.unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].id, "task-1");
    }

    #[tokio::test]
    async fn test_filter_by_column_id() {
        let storage = InMemoryStorage::new();

        let mut task1 = create_test_task("task-1", "Task 1");
        task1.column_id = Some("todo".to_string());

        let mut task2 = create_test_task("task-2", "Task 2");
        task2.column_id = Some("in-progress".to_string());

        storage.save(&task1).await.unwrap();
        storage.save(&task2).await.unwrap();

        let filter = TaskFilter {
            column_id: Some("todo".to_string()),
            ..Default::default()
        };

        let result = storage.list(&filter, &TaskSort::default()).await.unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].id, "task-1");
    }

    #[tokio::test]
    async fn test_combined_filters() {
        let storage = InMemoryStorage::new();

        let mut task1 = create_test_task("task-1", "Task 1");
        task1.status = TaskStatus::Pending;
        task1.priority = TaskPriority::High;

        let mut task2 = create_test_task("task-2", "Task 2");
        task2.status = TaskStatus::Pending;
        task2.priority = TaskPriority::Low;

        let mut task3 = create_test_task("task-3", "Task 3");
        task3.status = TaskStatus::Completed;
        task3.priority = TaskPriority::High;

        storage.save(&task1).await.unwrap();
        storage.save(&task2).await.unwrap();
        storage.save(&task3).await.unwrap();

        let filter = TaskFilter {
            status: Some(vec![TaskStatus::Pending]),
            priority: Some(vec![TaskPriority::High]),
            ..Default::default()
        };

        let result = storage.list(&filter, &TaskSort::default()).await.unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].id, "task-1");
    }
}

mod sorting {
    use super::*;
    use chrono::{Duration, Utc};

    #[tokio::test]
    async fn test_sort_by_priority_asc() {
        let storage = InMemoryStorage::new();

        let mut low = create_test_task("low", "Low");
        low.priority = TaskPriority::Low;

        let mut high = create_test_task("high", "High");
        high.priority = TaskPriority::High;

        storage.save(&low).await.unwrap();
        storage.save(&high).await.unwrap();

        let sort = TaskSort {
            field: TaskSortField::Priority,
            direction: SortDirection::Asc,
        };

        let result = storage.list(&TaskFilter::default(), &sort).await.unwrap();
        assert_eq!(result[0].id, "low");
        assert_eq!(result[1].id, "high");
    }

    #[tokio::test]
    async fn test_sort_by_priority_desc() {
        let storage = InMemoryStorage::new();

        let mut low = create_test_task("low", "Low");
        low.priority = TaskPriority::Low;

        let mut high = create_test_task("high", "High");
        high.priority = TaskPriority::High;

        storage.save(&low).await.unwrap();
        storage.save(&high).await.unwrap();

        let sort = TaskSort {
            field: TaskSortField::Priority,
            direction: SortDirection::Desc,
        };

        let result = storage.list(&TaskFilter::default(), &sort).await.unwrap();
        assert_eq!(result[0].id, "high");
        assert_eq!(result[1].id, "low");
    }

    #[tokio::test]
    async fn test_sort_by_title() {
        let storage = InMemoryStorage::new();

        storage.save(&create_test_task("z", "Zebra")).await.unwrap();
        storage.save(&create_test_task("a", "Apple")).await.unwrap();
        storage.save(&create_test_task("m", "Mango")).await.unwrap();

        let sort = TaskSort {
            field: TaskSortField::Title,
            direction: SortDirection::Asc,
        };

        let result = storage.list(&TaskFilter::default(), &sort).await.unwrap();
        assert_eq!(result[0].title, "Apple");
        assert_eq!(result[1].title, "Mango");
        assert_eq!(result[2].title, "Zebra");
    }

    #[tokio::test]
    async fn test_sort_by_due_date() {
        let storage = InMemoryStorage::new();

        let now = Utc::now();

        let mut task1 = create_test_task("task-1", "Task 1");
        task1.due_date = Some(now + Duration::days(3));

        let mut task2 = create_test_task("task-2", "Task 2");
        task2.due_date = Some(now + Duration::days(1));

        let mut task3 = create_test_task("task-3", "Task 3");
        task3.due_date = Some(now + Duration::days(2));

        storage.save(&task1).await.unwrap();
        storage.save(&task2).await.unwrap();
        storage.save(&task3).await.unwrap();

        let sort = TaskSort {
            field: TaskSortField::DueDate,
            direction: SortDirection::Asc,
        };

        let result = storage.list(&TaskFilter::default(), &sort).await.unwrap();
        assert_eq!(result[0].id, "task-2"); // Earliest due date
        assert_eq!(result[1].id, "task-3");
        assert_eq!(result[2].id, "task-1"); // Latest due date
    }
}

mod batch_operations {
    use super::*;

    #[tokio::test]
    async fn test_save_batch() {
        let storage = InMemoryStorage::new();

        let tasks = vec![
            create_test_task("task-1", "Task 1"),
            create_test_task("task-2", "Task 2"),
            create_test_task("task-3", "Task 3"),
        ];

        storage.save_batch(&tasks).await.unwrap();

        let result = storage.list(&TaskFilter::default(), &TaskSort::default()).await.unwrap();
        assert_eq!(result.len(), 3);
    }

    #[tokio::test]
    async fn test_count() {
        let storage = InMemoryStorage::new();

        for i in 0..10 {
            let task = create_test_task(&format!("task-{}", i), &format!("Task {}", i));
            storage.save(&task).await.unwrap();
        }

        let count = storage.count(&TaskFilter::default()).await.unwrap();
        assert_eq!(count, 10);
    }

    #[tokio::test]
    async fn test_count_with_filter() {
        let storage = InMemoryStorage::new();

        for i in 0..10 {
            let mut task = create_test_task(&format!("task-{}", i), &format!("Task {}", i));
            task.status = if i % 2 == 0 {
                TaskStatus::Pending
            } else {
                TaskStatus::Completed
            };
            storage.save(&task).await.unwrap();
        }

        let filter = TaskFilter {
            status: Some(vec![TaskStatus::Pending]),
            ..Default::default()
        };

        let count = storage.count(&filter).await.unwrap();
        assert_eq!(count, 5);
    }
}

mod initialization {
    use super::*;

    #[tokio::test]
    async fn test_with_tasks() {
        let tasks = vec![
            create_test_task("task-1", "Task 1"),
            create_test_task("task-2", "Task 2"),
        ];

        let storage = InMemoryStorage::with_tasks(tasks);

        let result = storage.list(&TaskFilter::default(), &TaskSort::default()).await.unwrap();
        assert_eq!(result.len(), 2);
    }

    #[tokio::test]
    async fn test_default() {
        let storage = InMemoryStorage::default();

        let result = storage.list(&TaskFilter::default(), &TaskSort::default()).await.unwrap();
        assert!(result.is_empty());
    }
}
