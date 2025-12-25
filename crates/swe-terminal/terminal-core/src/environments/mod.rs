//! Execution environment implementations

pub mod local_pty;

use std::collections::HashMap;
use std::sync::Arc;
use terminal_spi::ExecutionEnvironment;

/// Simple registry for execution environments using HashMap
///
/// Unlike rustratify::Registry which stores Box<P>, this stores Arc<dyn ExecutionEnvironment>
/// to allow cloning for async boundaries.
#[derive(Default)]
pub struct EnvironmentRegistry {
    environments: HashMap<String, Arc<dyn ExecutionEnvironment>>,
}

impl EnvironmentRegistry {
    pub fn new() -> Self {
        Self {
            environments: HashMap::new(),
        }
    }

    /// Register an environment
    pub fn register(&mut self, env: Arc<dyn ExecutionEnvironment>) {
        self.environments.insert(env.name().to_string(), env);
    }

    /// Get environment by name
    pub fn get(&self, name: &str) -> Option<Arc<dyn ExecutionEnvironment>> {
        self.environments.get(name).cloned()
    }

    /// Iterate over all environments
    pub fn iter(&self) -> impl Iterator<Item = &Arc<dyn ExecutionEnvironment>> {
        self.environments.values()
    }

    /// Check if registry is empty
    pub fn is_empty(&self) -> bool {
        self.environments.is_empty()
    }

    /// Number of registered environments
    pub fn len(&self) -> usize {
        self.environments.len()
    }
}

/// Create a default environment registry with LocalPty
pub fn default_registry() -> EnvironmentRegistry {
    let mut registry = EnvironmentRegistry::new();
    registry.register(Arc::new(local_pty::LocalPtyEnvironment::new()));
    registry
}
