//! Async provider trait (L2: SPI).
//!
//! Async version of the Provider trait for I/O-bound operations.

use crate::core::error::ProviderResult;
use async_trait::async_trait;
use std::any::Any;

/// Async provider trait for I/O-bound operations.
///
/// This trait is similar to `Provider` but with async methods for
/// long-running or I/O-bound operations.
#[async_trait]
pub trait AsyncProvider: Send + Sync {
    /// Returns the provider's name.
    fn name(&self) -> &str;

    /// Returns the file extensions this provider supports.
    fn extensions(&self) -> &[&str] {
        &[]
    }

    /// Check if this provider supports the given key.
    fn supports(&self, key: &str) -> bool {
        self.extensions()
            .iter()
            .any(|ext| key.ends_with(ext))
    }

    /// Process input asynchronously.
    async fn process(&self, input: &str) -> ProviderResult<String>;

    /// Returns priority for provider selection (higher = more priority).
    fn priority(&self) -> i32 {
        0
    }

    /// Cast to Any for downcasting.
    fn as_any(&self) -> &dyn Any;
}

/// Extension methods for AsyncProvider.
///
/// Note: For timeout/resilience patterns, use `rustboot-resilience`.
#[async_trait]
pub trait AsyncProviderExt: AsyncProvider {
    /// Try to process, returning None on error instead of Err.
    async fn try_process(&self, input: &str) -> Option<String> {
        self.process(input).await.ok()
    }
}

// Blanket implementation
impl<T: AsyncProvider + ?Sized> AsyncProviderExt for T {}

/// Make AsyncProvider cloneable via Box.
pub trait CloneableAsyncProvider: AsyncProvider {
    /// Clone into a boxed async provider.
    fn clone_box(&self) -> Box<dyn CloneableAsyncProvider>;
}

impl<T> CloneableAsyncProvider for T
where
    T: AsyncProvider + Clone + 'static,
{
    fn clone_box(&self) -> Box<dyn CloneableAsyncProvider> {
        Box::new(self.clone())
    }
}

impl Clone for Box<dyn CloneableAsyncProvider> {
    fn clone(&self) -> Self {
        (**self).clone_box()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone)]
    struct TestAsyncProvider {
        name: String,
    }

    #[async_trait]
    impl AsyncProvider for TestAsyncProvider {
        fn name(&self) -> &str {
            &self.name
        }

        fn extensions(&self) -> &[&str] {
            &[".txt"]
        }

        async fn process(&self, input: &str) -> ProviderResult<String> {
            // Simulate async work
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            Ok(format!("Processed: {}", input))
        }

        fn as_any(&self) -> &dyn Any {
            self
        }
    }

    #[tokio::test]
    async fn test_async_provider() {
        let provider = TestAsyncProvider {
            name: "test".to_string(),
        };

        assert_eq!(provider.name(), "test");
        assert!(provider.supports("file.txt"));
        assert!(!provider.supports("file.rs"));

        let result = provider.process("input").await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "Processed: input");
    }

    #[tokio::test]
    async fn test_try_process() {
        let provider = TestAsyncProvider {
            name: "test".to_string(),
        };

        let result = provider.try_process("input").await;
        assert!(result.is_some());
        assert_eq!(result.unwrap(), "Processed: input");
    }
}
