//! In-memory storage implementation for tasks
//!
//! This provides a simple in-memory storage for development and testing.
//! For production, replace with a persistent storage provider (e.g., SQLite).

use async_trait::async_trait;
use parking_lot::RwLock;
use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;
use taskman_common::*;
use taskman_spi::TaskStorageProvider;

/// In-memory storage implementation
#[derive(Debug)]
pub struct InMemoryStorage {
    tasks: Arc<RwLock<HashMap<String, Task>>>,
}

impl InMemoryStorage {
    pub fn new() -> Self {
        Self {
            tasks: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn with_tasks(tasks: Vec<Task>) -> Self {
        let map: HashMap<String, Task> = tasks.into_iter().map(|t| (t.id.clone(), t)).collect();
        Self {
            tasks: Arc::new(RwLock::new(map)),
        }
    }
}

impl Default for InMemoryStorage {
    fn default() -> Self {
        Self::new()
    }
}

impl rustratify::Provider for InMemoryStorage {
    fn name(&self) -> &'static str {
        "in-memory-storage"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[async_trait]
impl TaskStorageProvider for InMemoryStorage {
    async fn save(&self, task: &Task) -> TaskResult<()> {
        let mut tasks = self.tasks.write();
        tasks.insert(task.id.clone(), task.clone());
        Ok(())
    }

    async fn load(&self, id: &str) -> TaskResult<Option<Task>> {
        let tasks = self.tasks.read();
        Ok(tasks.get(id).cloned())
    }

    async fn delete(&self, id: &str) -> TaskResult<()> {
        let mut tasks = self.tasks.write();
        tasks.remove(id);
        Ok(())
    }

    async fn list(&self, filter: &TaskFilter, sort: &TaskSort) -> TaskResult<Vec<Task>> {
        let tasks = self.tasks.read();
        let mut result: Vec<Task> = tasks
            .values()
            .filter(|task| matches_filter(task, filter))
            .cloned()
            .collect();

        sort_tasks(&mut result, sort);
        Ok(result)
    }

    async fn count(&self, filter: &TaskFilter) -> TaskResult<usize> {
        let tasks = self.tasks.read();
        let count = tasks.values().filter(|task| matches_filter(task, filter)).count();
        Ok(count)
    }

    async fn save_batch(&self, tasks_to_save: &[Task]) -> TaskResult<()> {
        let mut tasks = self.tasks.write();
        for task in tasks_to_save {
            tasks.insert(task.id.clone(), task.clone());
        }
        Ok(())
    }
}

fn matches_filter(task: &Task, filter: &TaskFilter) -> bool {
    // Category filter
    if let Some(category) = &filter.category {
        if &task.category != category {
            return false;
        }
    }

    // Status filter
    if let Some(statuses) = &filter.status {
        if !statuses.contains(&task.status) {
            return false;
        }
    }

    // Priority filter
    if let Some(priorities) = &filter.priority {
        if !priorities.contains(&task.priority) {
            return false;
        }
    }

    // Assignee filter
    if let Some(assignee_id) = &filter.assignee_id {
        match &task.assignee {
            Some(assignee) if &assignee.id == assignee_id => {}
            _ => return false,
        }
    }

    // Tags filter
    if let Some(filter_tags) = &filter.tags {
        if let Some(task_tags) = &task.tags {
            if !filter_tags.iter().any(|t| task_tags.contains(t)) {
                return false;
            }
        } else {
            return false;
        }
    }

    // Search filter
    if let Some(search) = &filter.search {
        let search_lower = search.to_lowercase();
        let title_matches = task.title.to_lowercase().contains(&search_lower);
        let desc_matches = task
            .description
            .as_ref()
            .map(|d| d.to_lowercase().contains(&search_lower))
            .unwrap_or(false);
        if !title_matches && !desc_matches {
            return false;
        }
    }

    // Due date filters
    if let Some(due_before) = &filter.due_before {
        if let Some(due_date) = &task.due_date {
            if due_date > due_before {
                return false;
            }
        } else {
            return false;
        }
    }

    if let Some(due_after) = &filter.due_after {
        if let Some(due_date) = &task.due_date {
            if due_date < due_after {
                return false;
            }
        } else {
            return false;
        }
    }

    // Column filter
    if let Some(column_id) = &filter.column_id {
        if task.column_id.as_ref() != Some(column_id) {
            return false;
        }
    }

    true
}

fn sort_tasks(tasks: &mut [Task], sort: &TaskSort) {
    tasks.sort_by(|a, b| {
        let cmp = match sort.field {
            TaskSortField::Priority => a.priority.cmp(&b.priority),
            TaskSortField::DueDate => a.due_date.cmp(&b.due_date),
            TaskSortField::CreatedAt => a.created_at.cmp(&b.created_at),
            TaskSortField::UpdatedAt => a.updated_at.cmp(&b.updated_at),
            TaskSortField::Title => a.title.cmp(&b.title),
            TaskSortField::QueuePosition => a.queue_position.cmp(&b.queue_position),
        };

        match sort.direction {
            SortDirection::Asc => cmp,
            SortDirection::Desc => cmp.reverse(),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_save_and_load() {
        let storage = InMemoryStorage::new();
        let task = Task::new_project("task-1".to_string(), "Test Task".to_string());

        storage.save(&task).await.unwrap();
        let loaded = storage.load("task-1").await.unwrap();

        assert!(loaded.is_some());
        assert_eq!(loaded.unwrap().title, "Test Task");
    }

    #[tokio::test]
    async fn test_delete() {
        let storage = InMemoryStorage::new();
        let task = Task::new_project("task-1".to_string(), "Test Task".to_string());

        storage.save(&task).await.unwrap();
        storage.delete("task-1").await.unwrap();
        let loaded = storage.load("task-1").await.unwrap();

        assert!(loaded.is_none());
    }

    #[tokio::test]
    async fn test_filter_by_status() {
        let storage = InMemoryStorage::new();

        let mut task1 = Task::new_project("task-1".to_string(), "Task 1".to_string());
        task1.status = TaskStatus::Pending;

        let mut task2 = Task::new_project("task-2".to_string(), "Task 2".to_string());
        task2.status = TaskStatus::Completed;

        storage.save(&task1).await.unwrap();
        storage.save(&task2).await.unwrap();

        let filter = TaskFilter {
            status: Some(vec![TaskStatus::Pending]),
            ..Default::default()
        };
        let sort = TaskSort::default();

        let result = storage.list(&filter, &sort).await.unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].id, "task-1");
    }
}
