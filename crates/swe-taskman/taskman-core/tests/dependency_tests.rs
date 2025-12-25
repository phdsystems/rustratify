//! Dependency Manager Unit Tests
//!
//! Comprehensive tests for the DefaultDependencyManager implementation.

use taskman_api::DependencyManager;
use taskman_common::*;
use taskman_core::DefaultDependencyManager;

/// Helper to create a hard dependency
fn hard_dependency(task_id: &str) -> TaskDependency {
    TaskDependency {
        task_id: task_id.to_string(),
        dependency_type: DependencyType::Hard,
        condition: DependencyCondition::Success,
    }
}

/// Helper to create a soft dependency
fn soft_dependency(task_id: &str) -> TaskDependency {
    TaskDependency {
        task_id: task_id.to_string(),
        dependency_type: DependencyType::Soft,
        condition: DependencyCondition::Any,
    }
}

mod basic_operations {
    use super::*;

    #[tokio::test]
    async fn test_add_dependency() {
        let manager = DefaultDependencyManager::new();

        manager
            .add_dependency("task-b", hard_dependency("task-a"))
            .await
            .unwrap();

        let deps = manager.get_dependencies("task-b").await.unwrap();
        assert_eq!(deps.len(), 1);
        assert_eq!(deps[0].task_id, "task-a");
    }

    #[tokio::test]
    async fn test_add_multiple_dependencies() {
        let manager = DefaultDependencyManager::new();

        manager
            .add_dependency("task-c", hard_dependency("task-a"))
            .await
            .unwrap();
        manager
            .add_dependency("task-c", hard_dependency("task-b"))
            .await
            .unwrap();

        let deps = manager.get_dependencies("task-c").await.unwrap();
        assert_eq!(deps.len(), 2);
    }

    #[tokio::test]
    async fn test_remove_dependency() {
        let manager = DefaultDependencyManager::new();

        manager
            .add_dependency("task-b", hard_dependency("task-a"))
            .await
            .unwrap();
        manager
            .remove_dependency("task-b", "task-a")
            .await
            .unwrap();

        let deps = manager.get_dependencies("task-b").await.unwrap();
        assert!(deps.is_empty());
    }

    #[tokio::test]
    async fn test_get_dependents() {
        let manager = DefaultDependencyManager::new();

        // task-b and task-c both depend on task-a
        manager
            .add_dependency("task-b", hard_dependency("task-a"))
            .await
            .unwrap();
        manager
            .add_dependency("task-c", hard_dependency("task-a"))
            .await
            .unwrap();

        let dependents = manager.get_dependents("task-a").await.unwrap();
        assert_eq!(dependents.len(), 2);
        assert!(dependents.contains(&"task-b".to_string()));
        assert!(dependents.contains(&"task-c".to_string()));
    }
}

mod blocking_logic {
    use super::*;

    #[tokio::test]
    async fn test_is_blocked_with_pending_dependency() {
        let manager = DefaultDependencyManager::new();

        manager
            .add_dependency("task-b", hard_dependency("task-a"))
            .await
            .unwrap();

        // task-a not completed, so task-b should be blocked
        let is_blocked = manager.is_blocked("task-b").await.unwrap();
        assert!(is_blocked);
    }

    #[tokio::test]
    async fn test_is_ready_when_dependency_completed() {
        let manager = DefaultDependencyManager::new();

        manager
            .add_dependency("task-b", hard_dependency("task-a"))
            .await
            .unwrap();

        // Mark task-a as completed
        manager
            .notify_completion("task-a", TaskStatus::Completed)
            .await
            .unwrap();

        let is_ready = manager.is_ready("task-b").await.unwrap();
        assert!(is_ready);
    }

    #[tokio::test]
    async fn test_hard_dependency_requires_success() {
        let manager = DefaultDependencyManager::new();

        manager
            .add_dependency("task-b", hard_dependency("task-a"))
            .await
            .unwrap();

        // Mark task-a as failed
        manager
            .notify_completion("task-a", TaskStatus::Failed)
            .await
            .unwrap();

        // task-b should still be blocked (hard dependency requires success)
        let is_blocked = manager.is_blocked("task-b").await.unwrap();
        assert!(is_blocked);
    }

    #[tokio::test]
    async fn test_soft_dependency_any_completion() {
        let manager = DefaultDependencyManager::new();

        manager
            .add_dependency("task-b", soft_dependency("task-a"))
            .await
            .unwrap();

        // Mark task-a as failed
        manager
            .notify_completion("task-a", TaskStatus::Failed)
            .await
            .unwrap();

        // task-b should be ready (soft dependency accepts any completion)
        let is_ready = manager.is_ready("task-b").await.unwrap();
        assert!(is_ready);
    }

    #[tokio::test]
    async fn test_task_with_no_dependencies_is_ready() {
        let manager = DefaultDependencyManager::new();

        let is_ready = manager.is_ready("standalone-task").await.unwrap();
        assert!(is_ready);
    }
}

mod cycle_detection {
    use super::*;

    #[tokio::test]
    async fn test_detect_simple_cycle() {
        let manager = DefaultDependencyManager::new();

        // Create a cycle: A -> B -> A
        manager
            .add_dependency("task-b", hard_dependency("task-a"))
            .await
            .unwrap();
        manager
            .add_dependency("task-a", hard_dependency("task-b"))
            .await
            .unwrap();

        let cycles = manager.detect_cycles().await.unwrap();
        assert!(!cycles.is_empty());
    }

    #[tokio::test]
    async fn test_detect_longer_cycle() {
        let manager = DefaultDependencyManager::new();

        // Create a cycle: A -> B -> C -> A
        manager
            .add_dependency("task-b", hard_dependency("task-a"))
            .await
            .unwrap();
        manager
            .add_dependency("task-c", hard_dependency("task-b"))
            .await
            .unwrap();
        manager
            .add_dependency("task-a", hard_dependency("task-c"))
            .await
            .unwrap();

        let cycles = manager.detect_cycles().await.unwrap();
        assert!(!cycles.is_empty());
    }

    #[tokio::test]
    async fn test_no_cycle_in_valid_dag() {
        let manager = DefaultDependencyManager::new();

        // Valid DAG: A -> B -> D
        //            A -> C -> D
        manager
            .add_dependency("task-b", hard_dependency("task-a"))
            .await
            .unwrap();
        manager
            .add_dependency("task-c", hard_dependency("task-a"))
            .await
            .unwrap();
        manager
            .add_dependency("task-d", hard_dependency("task-b"))
            .await
            .unwrap();
        manager
            .add_dependency("task-d", hard_dependency("task-c"))
            .await
            .unwrap();

        let cycles = manager.detect_cycles().await.unwrap();
        assert!(cycles.is_empty());
    }
}

mod execution_order {
    use super::*;

    #[tokio::test]
    async fn test_topological_sort_simple() {
        let manager = DefaultDependencyManager::new();

        // A -> B -> C
        manager
            .add_dependency("task-b", hard_dependency("task-a"))
            .await
            .unwrap();
        manager
            .add_dependency("task-c", hard_dependency("task-b"))
            .await
            .unwrap();

        let order = manager
            .get_execution_order(vec![
                "task-a".to_string(),
                "task-b".to_string(),
                "task-c".to_string(),
            ])
            .await
            .unwrap();

        // A should come before B, B before C
        let a_pos = order.iter().position(|x| x == "task-a").unwrap();
        let b_pos = order.iter().position(|x| x == "task-b").unwrap();
        let c_pos = order.iter().position(|x| x == "task-c").unwrap();

        assert!(a_pos < b_pos);
        assert!(b_pos < c_pos);
    }

    #[tokio::test]
    async fn test_topological_sort_diamond() {
        let manager = DefaultDependencyManager::new();

        // Diamond dependency:
        //     A
        //    / \
        //   B   C
        //    \ /
        //     D
        manager
            .add_dependency("task-b", hard_dependency("task-a"))
            .await
            .unwrap();
        manager
            .add_dependency("task-c", hard_dependency("task-a"))
            .await
            .unwrap();
        manager
            .add_dependency("task-d", hard_dependency("task-b"))
            .await
            .unwrap();
        manager
            .add_dependency("task-d", hard_dependency("task-c"))
            .await
            .unwrap();

        let order = manager
            .get_execution_order(vec![
                "task-a".to_string(),
                "task-b".to_string(),
                "task-c".to_string(),
                "task-d".to_string(),
            ])
            .await
            .unwrap();

        let a_pos = order.iter().position(|x| x == "task-a").unwrap();
        let b_pos = order.iter().position(|x| x == "task-b").unwrap();
        let c_pos = order.iter().position(|x| x == "task-c").unwrap();
        let d_pos = order.iter().position(|x| x == "task-d").unwrap();

        // A must come first
        assert!(a_pos < b_pos);
        assert!(a_pos < c_pos);

        // D must come last
        assert!(d_pos > b_pos);
        assert!(d_pos > c_pos);
    }

    #[tokio::test]
    async fn test_execution_order_independent_tasks() {
        let manager = DefaultDependencyManager::new();

        // No dependencies - order doesn't matter but should include all tasks
        let order = manager
            .get_execution_order(vec![
                "task-a".to_string(),
                "task-b".to_string(),
                "task-c".to_string(),
            ])
            .await
            .unwrap();

        assert_eq!(order.len(), 3);
        assert!(order.contains(&"task-a".to_string()));
        assert!(order.contains(&"task-b".to_string()));
        assert!(order.contains(&"task-c".to_string()));
    }
}

mod notify_completion {
    use super::*;

    #[tokio::test]
    async fn test_notify_completion_returns_unblocked_tasks() {
        let manager = DefaultDependencyManager::new();

        // task-b and task-c depend on task-a
        manager
            .add_dependency("task-b", hard_dependency("task-a"))
            .await
            .unwrap();
        manager
            .add_dependency("task-c", hard_dependency("task-a"))
            .await
            .unwrap();

        // Mark task-a as completed
        let unblocked = manager
            .notify_completion("task-a", TaskStatus::Completed)
            .await
            .unwrap();

        assert_eq!(unblocked.len(), 2);
        assert!(unblocked.contains(&"task-b".to_string()));
        assert!(unblocked.contains(&"task-c".to_string()));
    }

    #[tokio::test]
    async fn test_notify_completion_partial_unblock() {
        let manager = DefaultDependencyManager::new();

        // task-c depends on both task-a and task-b
        manager
            .add_dependency("task-c", hard_dependency("task-a"))
            .await
            .unwrap();
        manager
            .add_dependency("task-c", hard_dependency("task-b"))
            .await
            .unwrap();

        // Complete only task-a
        let unblocked = manager
            .notify_completion("task-a", TaskStatus::Completed)
            .await
            .unwrap();

        // task-c should NOT be unblocked yet
        assert!(unblocked.is_empty());

        // Complete task-b
        let unblocked = manager
            .notify_completion("task-b", TaskStatus::Completed)
            .await
            .unwrap();

        // Now task-c should be unblocked
        assert!(unblocked.contains(&"task-c".to_string()));
    }
}

mod graph_visualization {
    use super::*;

    #[tokio::test]
    async fn test_build_graph() {
        let manager = DefaultDependencyManager::new();

        // A -> B -> C
        manager
            .add_dependency("task-b", hard_dependency("task-a"))
            .await
            .unwrap();
        manager
            .add_dependency("task-c", hard_dependency("task-b"))
            .await
            .unwrap();

        let graph = manager
            .build_graph(vec![
                "task-a".to_string(),
                "task-b".to_string(),
                "task-c".to_string(),
            ])
            .await
            .unwrap();

        assert_eq!(graph.nodes.len(), 3);
        assert!(!graph.has_cycles);

        // Find task-b node
        let task_b = graph.nodes.iter().find(|n| n.id == "task-b").unwrap();
        assert!(task_b.dependencies.contains(&"task-a".to_string()));
        assert!(task_b.dependents.contains(&"task-c".to_string()));
    }

    #[tokio::test]
    async fn test_build_graph_with_cycle() {
        let manager = DefaultDependencyManager::new();

        // Create a cycle
        manager
            .add_dependency("task-b", hard_dependency("task-a"))
            .await
            .unwrap();
        manager
            .add_dependency("task-a", hard_dependency("task-b"))
            .await
            .unwrap();

        let graph = manager
            .build_graph(vec!["task-a".to_string(), "task-b".to_string()])
            .await
            .unwrap();

        assert!(graph.has_cycles);
        assert!(graph.cycles.is_some());
    }
}
