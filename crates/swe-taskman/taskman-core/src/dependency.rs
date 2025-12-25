//! Dependency graph manager with cycle detection
//!
//! This module manages task dependencies using a directed acyclic graph (DAG).
//! It provides topological sorting for execution order and cycle detection.

use async_trait::async_trait;
use parking_lot::RwLock;
use petgraph::algo::{is_cyclic_directed, toposort};
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::Direction;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use taskman_api::DependencyManager;
use taskman_common::*;

/// Default dependency manager using petgraph
pub struct DefaultDependencyManager {
    /// The dependency graph
    graph: Arc<RwLock<DiGraph<String, DependencyType>>>,
    /// Map from task ID to node index
    node_map: Arc<RwLock<HashMap<String, NodeIndex>>>,
    /// Map from task ID to dependency details
    dependency_details: Arc<RwLock<HashMap<String, Vec<TaskDependency>>>>,
    /// Task completion status (for checking if dependencies are satisfied)
    completed_tasks: Arc<RwLock<HashMap<String, TaskStatus>>>,
}

impl DefaultDependencyManager {
    pub fn new() -> Self {
        Self {
            graph: Arc::new(RwLock::new(DiGraph::new())),
            node_map: Arc::new(RwLock::new(HashMap::new())),
            dependency_details: Arc::new(RwLock::new(HashMap::new())),
            completed_tasks: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Get or create a node for a task ID
    fn get_or_create_node(&self, task_id: &str) -> NodeIndex {
        let mut graph = self.graph.write();
        let mut node_map = self.node_map.write();

        if let Some(&idx) = node_map.get(task_id) {
            idx
        } else {
            let idx = graph.add_node(task_id.to_string());
            node_map.insert(task_id.to_string(), idx);
            idx
        }
    }

    /// Remove a node from the graph if it has no edges
    fn cleanup_orphan_node(&self, task_id: &str) {
        let mut graph = self.graph.write();
        let mut node_map = self.node_map.write();

        if let Some(&idx) = node_map.get(task_id) {
            let has_edges = graph
                .edges_directed(idx, Direction::Incoming)
                .next()
                .is_some()
                || graph
                    .edges_directed(idx, Direction::Outgoing)
                    .next()
                    .is_some();

            if !has_edges {
                graph.remove_node(idx);
                node_map.remove(task_id);
            }
        }
    }

    /// Check if a dependency is satisfied based on completion status
    fn is_dependency_satisfied(&self, dep: &TaskDependency) -> bool {
        let completed = self.completed_tasks.read();

        if let Some(status) = completed.get(&dep.task_id) {
            match dep.condition {
                DependencyCondition::Success => *status == TaskStatus::Completed,
                DependencyCondition::Failure => *status == TaskStatus::Failed,
                DependencyCondition::Any => status.is_terminal(),
            }
        } else {
            false
        }
    }
}

impl Default for DefaultDependencyManager {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl DependencyManager for DefaultDependencyManager {
    async fn add_dependency(&self, task_id: &str, dep: TaskDependency) -> TaskResult<()> {
        // Get or create nodes
        let task_node = self.get_or_create_node(task_id);
        let dep_node = self.get_or_create_node(&dep.task_id);

        // Add edge: task_id depends on dep.task_id
        // Edge goes FROM dependent TO dependency
        {
            let mut graph = self.graph.write();
            graph.add_edge(task_node, dep_node, dep.dependency_type);

            // Check for cycles
            if is_cyclic_directed(&*graph) {
                // Remove the edge we just added
                if let Some(edge) = graph.find_edge(task_node, dep_node) {
                    graph.remove_edge(edge);
                }
                return Err(TaskError::CyclicDependency(
                    task_id.to_string(),
                    dep.task_id.clone(),
                ));
            }
        }

        // Store dependency details
        {
            let mut details = self.dependency_details.write();
            details
                .entry(task_id.to_string())
                .or_insert_with(Vec::new)
                .push(dep);
        }

        Ok(())
    }

    async fn remove_dependency(&self, task_id: &str, dep_id: &str) -> TaskResult<()> {
        let node_map = self.node_map.read();

        if let (Some(&task_node), Some(&dep_node)) = (node_map.get(task_id), node_map.get(dep_id)) {
            drop(node_map);

            let mut graph = self.graph.write();
            if let Some(edge) = graph.find_edge(task_node, dep_node) {
                graph.remove_edge(edge);
            }
            drop(graph);

            // Remove from dependency details
            let mut details = self.dependency_details.write();
            if let Some(deps) = details.get_mut(task_id) {
                deps.retain(|d| d.task_id != dep_id);
            }

            // Clean up orphan nodes
            self.cleanup_orphan_node(task_id);
            self.cleanup_orphan_node(dep_id);
        }

        Ok(())
    }

    async fn get_dependencies(&self, task_id: &str) -> TaskResult<Vec<TaskDependency>> {
        let details = self.dependency_details.read();
        Ok(details.get(task_id).cloned().unwrap_or_default())
    }

    async fn get_dependents(&self, task_id: &str) -> TaskResult<Vec<String>> {
        let graph = self.graph.read();
        let node_map = self.node_map.read();

        let mut dependents = Vec::new();

        if let Some(&node_idx) = node_map.get(task_id) {
            // Find all nodes that have an edge TO this node
            for neighbor in graph.neighbors_directed(node_idx, Direction::Incoming) {
                dependents.push(graph[neighbor].clone());
            }
        }

        Ok(dependents)
    }

    async fn is_blocked(&self, task_id: &str) -> TaskResult<bool> {
        let details = self.dependency_details.read();

        if let Some(deps) = details.get(task_id) {
            for dep in deps {
                if !self.is_dependency_satisfied(dep) {
                    return Ok(true);
                }
            }
        }

        Ok(false)
    }

    async fn is_ready(&self, task_id: &str) -> TaskResult<bool> {
        Ok(!self.is_blocked(task_id).await?)
    }

    async fn get_execution_order(&self, task_ids: Vec<String>) -> TaskResult<Vec<String>> {
        let graph = self.graph.read();
        let node_map = self.node_map.read();

        // Create a subgraph with only the requested tasks
        let task_set: HashSet<&String> = task_ids.iter().collect();

        match toposort(&*graph, None) {
            Ok(sorted) => {
                let ordered: Vec<String> = sorted
                    .into_iter()
                    .map(|idx| graph[idx].clone())
                    .filter(|id| task_set.contains(id))
                    .rev() // Reverse because toposort gives dependencies first
                    .collect();
                Ok(ordered)
            }
            Err(_) => Err(TaskError::Internal(
                "Unexpected cycle in dependency graph".to_string(),
            )),
        }
    }

    async fn detect_cycles(&self) -> TaskResult<Vec<Vec<String>>> {
        let graph = self.graph.read();

        // For now, just check if there are any cycles
        // A more sophisticated implementation would find all cycle paths
        if is_cyclic_directed(&*graph) {
            // Return a placeholder - finding all cycles is complex
            Ok(vec![vec!["cycle detected".to_string()]])
        } else {
            Ok(vec![])
        }
    }

    async fn build_graph(&self, task_ids: Vec<String>) -> TaskResult<DependencyGraph> {
        // Clone the data we need to avoid holding locks across await
        let (details_clone, completed_clone) = {
            let details = self.dependency_details.read();
            let completed = self.completed_tasks.read();
            (details.clone(), completed.clone())
        };

        let task_set: HashSet<&String> = task_ids.iter().collect();

        let mut nodes = Vec::new();
        for task_id in &task_ids {
            let deps = details_clone.get(task_id).cloned().unwrap_or_default();
            let dependents = self.get_dependents(task_id).await?;

            let status = completed_clone.get(task_id).cloned().unwrap_or(TaskStatus::Pending);

            nodes.push(DependencyGraphNode {
                id: task_id.clone(),
                title: task_id.clone(), // Would need task store to get actual title
                status,
                dependencies: deps
                    .iter()
                    .filter(|d| task_set.contains(&d.task_id))
                    .map(|d| d.task_id.clone())
                    .collect(),
                dependents: dependents
                    .into_iter()
                    .filter(|d| task_set.contains(d))
                    .collect(),
            });
        }

        let cycles = self.detect_cycles().await?;
        let has_cycles = !cycles.is_empty();

        Ok(DependencyGraph {
            nodes,
            has_cycles,
            cycles: if has_cycles { Some(cycles) } else { None },
        })
    }

    async fn notify_completion(&self, task_id: &str, status: TaskStatus) -> TaskResult<Vec<String>> {
        // Update completion status
        {
            let mut completed = self.completed_tasks.write();
            completed.insert(task_id.to_string(), status);
        }

        // Find all tasks that were waiting on this one
        let dependents = self.get_dependents(task_id).await?;

        // Check which dependents are now unblocked
        let mut unblocked = Vec::new();
        for dependent in dependents {
            if self.is_ready(&dependent).await? {
                unblocked.push(dependent);
            }
        }

        Ok(unblocked)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_add_dependency() {
        let manager = DefaultDependencyManager::new();

        let dep = TaskDependency {
            task_id: "task-b".to_string(),
            dependency_type: DependencyType::Hard,
            condition: DependencyCondition::Success,
        };

        manager.add_dependency("task-a", dep).await.unwrap();

        let deps = manager.get_dependencies("task-a").await.unwrap();
        assert_eq!(deps.len(), 1);
        assert_eq!(deps[0].task_id, "task-b");
    }

    #[tokio::test]
    async fn test_cycle_detection() {
        let manager = DefaultDependencyManager::new();

        // A depends on B
        let dep1 = TaskDependency {
            task_id: "task-b".to_string(),
            dependency_type: DependencyType::Hard,
            condition: DependencyCondition::Success,
        };
        manager.add_dependency("task-a", dep1).await.unwrap();

        // B depends on A (would create cycle)
        let dep2 = TaskDependency {
            task_id: "task-a".to_string(),
            dependency_type: DependencyType::Hard,
            condition: DependencyCondition::Success,
        };
        let result = manager.add_dependency("task-b", dep2).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), TaskError::CyclicDependency(_, _)));
    }

    #[tokio::test]
    async fn test_execution_order() {
        let manager = DefaultDependencyManager::new();

        // C depends on B, B depends on A
        // Execution order should be: A, B, C
        manager
            .add_dependency(
                "task-c",
                TaskDependency {
                    task_id: "task-b".to_string(),
                    dependency_type: DependencyType::Hard,
                    condition: DependencyCondition::Success,
                },
            )
            .await
            .unwrap();

        manager
            .add_dependency(
                "task-b",
                TaskDependency {
                    task_id: "task-a".to_string(),
                    dependency_type: DependencyType::Hard,
                    condition: DependencyCondition::Success,
                },
            )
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

        assert_eq!(order, vec!["task-a", "task-b", "task-c"]);
    }

    #[tokio::test]
    async fn test_is_blocked() {
        let manager = DefaultDependencyManager::new();

        // A depends on B
        manager
            .add_dependency(
                "task-a",
                TaskDependency {
                    task_id: "task-b".to_string(),
                    dependency_type: DependencyType::Hard,
                    condition: DependencyCondition::Success,
                },
            )
            .await
            .unwrap();

        // A should be blocked because B hasn't completed
        assert!(manager.is_blocked("task-a").await.unwrap());

        // Complete B
        manager
            .notify_completion("task-b", TaskStatus::Completed)
            .await
            .unwrap();

        // A should now be unblocked
        assert!(!manager.is_blocked("task-a").await.unwrap());
    }
}
