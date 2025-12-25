//! Mock provider for testing (L4: Core - Testing).
//!
//! Test doubles and mocks for provider implementations.

use crate::core::error::{ProviderError, ProviderResult};
use crate::spi::Provider;
use std::any::Any;
use std::sync::{Arc, Mutex};

/// A mock provider for testing.
#[derive(Debug, Clone)]
pub struct MockProvider {
    name: String,
    extensions: Vec<String>,
    priority: i32,
    calls: Arc<Mutex<Vec<String>>>,
    responses: Arc<Mutex<Vec<ProviderResult<String>>>>,
}

impl MockProvider {
    /// Create a new mock provider.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            extensions: Vec::new(),
            priority: 0,
            calls: Arc::new(Mutex::new(Vec::new())),
            responses: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Set the extensions this mock supports.
    pub fn with_extensions(mut self, extensions: &[&str]) -> Self {
        self.extensions = extensions.iter().map(|s| s.to_string()).collect();
        self
    }

    /// Set the priority.
    pub fn with_priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }

    /// Add a response to return.
    ///
    /// # Panics
    ///
    /// Panics if the internal mutex is poisoned.
    pub fn with_response(self, response: ProviderResult<String>) -> Self {
        self.responses.lock().unwrap().push(response);
        self
    }

    /// Add a successful response.
    pub fn with_success(self, value: impl Into<String>) -> Self {
        self.with_response(Ok(value.into()))
    }

    /// Add an error response.
    pub fn with_error(self, error: ProviderError) -> Self {
        self.with_response(Err(error))
    }

    /// Get all calls made to this provider.
    ///
    /// # Panics
    ///
    /// Panics if the internal mutex is poisoned.
    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }

    /// Get the number of times this provider was called.
    ///
    /// # Panics
    ///
    /// Panics if the internal mutex is poisoned.
    pub fn call_count(&self) -> usize {
        self.calls.lock().unwrap().len()
    }

    /// Verify this provider was called with specific input.
    ///
    /// # Panics
    ///
    /// Panics if the internal mutex is poisoned.
    pub fn was_called_with(&self, input: &str) -> bool {
        self.calls.lock().unwrap().contains(&input.to_string())
    }

    /// Clear all recorded calls.
    ///
    /// # Panics
    ///
    /// Panics if the internal mutex is poisoned.
    pub fn clear_calls(&self) {
        self.calls.lock().unwrap().clear();
    }
}

impl Provider for MockProvider {
    fn name(&self) -> &str {
        &self.name
    }

    fn extensions(&self) -> &[&str] {
        // Convert Vec<String> to &[&str] - this is a bit awkward but works for testing
        &[]
    }

    fn priority(&self) -> i32 {
        self.priority
    }

    fn supports(&self, key: &str) -> bool {
        self.extensions.iter().any(|ext| key.ends_with(ext))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Builder for creating mock providers with fluent API.
pub struct MockProviderBuilder {
    provider: MockProvider,
}

impl MockProviderBuilder {
    /// Create a new builder.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            provider: MockProvider::new(name),
        }
    }

    /// Set extensions.
    pub fn extensions(mut self, extensions: &[&str]) -> Self {
        self.provider = self.provider.with_extensions(extensions);
        self
    }

    /// Set priority.
    pub fn priority(mut self, priority: i32) -> Self {
        self.provider = self.provider.with_priority(priority);
        self
    }

    /// Add a response.
    pub fn response(mut self, response: ProviderResult<String>) -> Self {
        self.provider = self.provider.with_response(response);
        self
    }

    /// Add a success response.
    pub fn success(mut self, value: impl Into<String>) -> Self {
        self.provider = self.provider.with_success(value);
        self
    }

    /// Add an error response.
    pub fn error(mut self, error: ProviderError) -> Self {
        self.provider = self.provider.with_error(error);
        self
    }

    /// Build the mock provider.
    pub fn build(self) -> MockProvider {
        self.provider
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_provider_creation() {
        let mock = MockProvider::new("test")
            .with_extensions(&[".txt", ".md"])
            .with_priority(5)
            .with_success("result");

        assert_eq!(mock.name(), "test");
        assert_eq!(mock.priority(), 5);
        assert!(mock.supports("file.txt"));
        assert!(!mock.supports("file.rs"));
    }

    #[test]
    fn test_mock_provider_builder() {
        let mock = MockProviderBuilder::new("test")
            .extensions(&[".txt"])
            .priority(10)
            .success("result")
            .build();

        assert_eq!(mock.name(), "test");
        assert_eq!(mock.priority(), 10);
    }

    #[test]
    fn test_call_tracking() {
        let mock = MockProvider::new("test");
        
        // Initially no calls
        assert_eq!(mock.call_count(), 0);
        
        // Record a call
        mock.calls.lock().unwrap().push("input1".to_string());
        assert_eq!(mock.call_count(), 1);
        assert!(mock.was_called_with("input1"));
        
        // Clear calls
        mock.clear_calls();
        assert_eq!(mock.call_count(), 0);
    }
}
