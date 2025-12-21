//! Test registry utilities (L4: Core - Testing).
//!
//! Helper utilities for testing registry-based code.

use crate::core::Registry;
use crate::spi::Provider;

/// A test registry builder for easy setup in tests.
pub struct TestRegistryBuilder<T: Provider + ?Sized> {
    providers: Vec<Box<T>>,
}

impl<T: Provider + ?Sized> TestRegistryBuilder<T> {
    /// Create a new test registry builder.
    pub fn new() -> Self {
        Self {
            providers: Vec::new(),
        }
    }

    /// Add a provider to the registry.
    pub fn with_provider(mut self, provider: Box<T>) -> Self {
        self.providers.push(provider);
        self
    }

    /// Build the registry.
    pub fn build(self) -> Registry<T> {
        let mut registry = Registry::new();
        for provider in self.providers {
            let _ = registry.register(provider);
        }
        registry
    }
}

impl<T: Provider + ?Sized> Default for TestRegistryBuilder<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::MockProvider;

    #[test]
    fn test_registry_builder() {
        let registry = TestRegistryBuilder::new()
            .with_provider(Box::new(MockProvider::new("provider1").with_extensions(&[".txt"])))
            .with_provider(Box::new(MockProvider::new("provider2").with_extensions(&[".md"])))
            .build();

        assert_eq!(registry.count(), 2);
        assert!(registry.find("file.txt").is_some());
        assert!(registry.find("file.md").is_some());
    }
}
