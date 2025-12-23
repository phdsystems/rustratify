//! Application state and registry management

use crate::spi::{CsvProcessor, JsonProcessor, MarkdownProcessor, YamlProcessor};
use rustratify::{Provider, Registry};
use std::sync::{Arc, RwLock};

/// Application state containing the provider registry
#[derive(Clone)]
pub struct AppState {
    /// Thread-safe registry of file processors
    pub registry: Arc<RwLock<Registry<dyn Provider>>>,
}

impl AppState {
    /// Create a new AppState with all processors registered
    pub fn new() -> Self {
        let mut registry: Registry<dyn Provider> = Registry::new();

        // Register all file processors
        registry.register(Box::new(JsonProcessor::new()));
        registry.register(Box::new(YamlProcessor::new()));
        registry.register(Box::new(CsvProcessor::new()));
        registry.register(Box::new(MarkdownProcessor::new()));

        Self {
            registry: Arc::new(RwLock::new(registry)),
        }
    }

    /// Get a read lock on the registry
    pub fn read_registry(&self) -> std::sync::RwLockReadGuard<'_, Registry<dyn Provider>> {
        self.registry.read().unwrap()
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
