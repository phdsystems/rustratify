//! File processor service API
//!
//! Consumer-facing API for file processing operations.

use crate::common::{ProcessingResult, ProcessorInfo};
use async_trait::async_trait;

/// File processor service API
///
/// This trait defines the consumer-facing API for file processing.
/// Core (L4) provides the implementation.
#[async_trait]
pub trait FileProcessorService: Send + Sync {
    /// Process file content by detecting the appropriate processor
    fn process_content(&self, filename: &str, content: &str) -> Result<ProcessingResult, String>;

    /// List all available processors
    fn list_processors(&self) -> Vec<ProcessorInfo>;

    /// Check if a file type is supported
    fn is_supported(&self, filename: &str) -> bool;

    /// Get processor info for a specific file
    fn get_processor_info(&self, filename: &str) -> Option<ProcessorInfo>;
}

/// Registry service API
///
/// Consumer-facing API for managing providers in the registry.
pub trait RegistryService<T: ?Sized> {
    /// Register a new provider
    fn register_provider(&mut self, provider: Box<T>);

    /// Get the number of registered providers
    fn provider_count(&self) -> usize;

    /// Check if registry is empty
    fn is_empty(&self) -> bool;

    /// Get all provider names
    fn provider_names(&self) -> Vec<String>;
}
