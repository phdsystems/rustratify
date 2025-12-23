//! AsyncProvider tests for Rustratify
//!
//! Tests for async provider trait, extensions, and timeout handling.

use rustratify::prelude::*;
use rustratify::{
    AsyncProvider, AsyncProviderExt, CloneableAsyncProvider, ProviderError, ProviderResult,
};
use std::any::Any;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

// =============================================================================
// Test Async Providers
// =============================================================================

/// A simple async provider for testing
#[derive(Debug, Clone)]
struct SimpleAsyncProvider {
    name: String,
    extensions: Vec<&'static str>,
    delay_ms: u64,
}

impl SimpleAsyncProvider {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            extensions: vec![],
            delay_ms: 0,
        }
    }

    fn with_extensions(mut self, extensions: Vec<&'static str>) -> Self {
        self.extensions = extensions;
        self
    }

    fn with_delay(mut self, delay_ms: u64) -> Self {
        self.delay_ms = delay_ms;
        self
    }
}

#[async_trait]
impl AsyncProvider for SimpleAsyncProvider {
    fn name(&self) -> &str {
        &self.name
    }

    fn extensions(&self) -> &[&str] {
        &self.extensions
    }

    async fn process(&self, input: &str) -> ProviderResult<String> {
        if self.delay_ms > 0 {
            tokio::time::sleep(Duration::from_millis(self.delay_ms)).await;
        }
        Ok(format!("[{}] Processed: {}", self.name, input))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// An async provider that can fail
#[derive(Debug, Clone)]
struct FailingAsyncProvider {
    name: String,
    should_fail: bool,
}

impl FailingAsyncProvider {
    fn new(name: &str, should_fail: bool) -> Self {
        Self {
            name: name.to_string(),
            should_fail,
        }
    }
}

#[async_trait]
impl AsyncProvider for FailingAsyncProvider {
    fn name(&self) -> &str {
        &self.name
    }

    async fn process(&self, input: &str) -> ProviderResult<String> {
        if self.should_fail {
            Err(ProviderError::ExecutionFailed(format!(
                "Failed to process: {}",
                input
            )))
        } else {
            Ok(format!("Processed: {}", input))
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Async provider that counts calls
struct CountingAsyncProvider {
    name: String,
    call_count: Arc<AtomicU32>,
}

impl CountingAsyncProvider {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            call_count: Arc::new(AtomicU32::new(0)),
        }
    }

    fn count(&self) -> u32 {
        self.call_count.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl AsyncProvider for CountingAsyncProvider {
    fn name(&self) -> &str {
        &self.name
    }

    async fn process(&self, input: &str) -> ProviderResult<String> {
        self.call_count.fetch_add(1, Ordering::SeqCst);
        Ok(format!("Counted: {}", input))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

// =============================================================================
// Basic AsyncProvider Tests
// =============================================================================

#[tokio::test]
async fn test_async_provider_name() {
    let provider = SimpleAsyncProvider::new("test-provider");
    assert_eq!(provider.name(), "test-provider");
}

#[tokio::test]
async fn test_async_provider_extensions() {
    let provider = SimpleAsyncProvider::new("test").with_extensions(vec![".txt", ".md"]);

    assert_eq!(provider.extensions(), &[".txt", ".md"]);
}

#[tokio::test]
async fn test_async_provider_supports() {
    let provider = SimpleAsyncProvider::new("test").with_extensions(vec![".txt", ".md"]);

    assert!(provider.supports("document.txt"));
    assert!(provider.supports("README.md"));
    assert!(!provider.supports("code.rs"));
}

#[tokio::test]
async fn test_async_provider_supports_empty_extensions() {
    let provider = SimpleAsyncProvider::new("test");

    // No extensions means no support
    assert!(!provider.supports("anything.txt"));
}

#[tokio::test]
async fn test_async_provider_process() {
    let provider = SimpleAsyncProvider::new("processor");

    let result = provider.process("hello world").await;
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "[processor] Processed: hello world");
}

#[tokio::test]
async fn test_async_provider_process_multiple() {
    let provider = SimpleAsyncProvider::new("multi");

    let inputs = vec!["first", "second", "third"];
    for input in inputs {
        let result = provider.process(input).await;
        assert!(result.is_ok());
        assert!(result.unwrap().contains(input));
    }
}

#[tokio::test]
async fn test_async_provider_default_priority() {
    let provider = SimpleAsyncProvider::new("test");
    assert_eq!(provider.priority(), 0);
}

#[tokio::test]
async fn test_async_provider_as_any() {
    let provider = SimpleAsyncProvider::new("test");
    let any_ref = provider.as_any();

    assert!(any_ref.is::<SimpleAsyncProvider>());
}

// =============================================================================
// AsyncProviderExt Tests
// =============================================================================

#[tokio::test]
async fn test_process_with_timeout_success() {
    let provider = SimpleAsyncProvider::new("fast").with_delay(10);

    let result = provider
        .process_with_timeout("input", Duration::from_millis(1000))
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_process_with_timeout_failure() {
    let provider = SimpleAsyncProvider::new("slow").with_delay(500);

    let result = provider
        .process_with_timeout("input", Duration::from_millis(50))
        .await;

    assert!(result.is_err());
    match result.unwrap_err() {
        ProviderError::Timeout(ms) => assert!(ms >= 50),
        other => panic!("Expected Timeout error, got: {:?}", other),
    }
}

#[tokio::test]
async fn test_try_process_success() {
    let provider = FailingAsyncProvider::new("success", false);

    let result = provider.try_process("input").await;
    assert!(result.is_some());
    assert_eq!(result.unwrap(), "Processed: input");
}

#[tokio::test]
async fn test_try_process_failure_returns_none() {
    let provider = FailingAsyncProvider::new("failure", true);

    let result = provider.try_process("input").await;
    assert!(result.is_none());
}

#[tokio::test]
async fn test_try_process_multiple() {
    let success_provider = FailingAsyncProvider::new("success", false);
    let failure_provider = FailingAsyncProvider::new("failure", true);

    let results: Vec<Option<String>> = vec![
        success_provider.try_process("a").await,
        failure_provider.try_process("b").await,
        success_provider.try_process("c").await,
    ];

    assert_eq!(results.len(), 3);
    assert!(results[0].is_some());
    assert!(results[1].is_none());
    assert!(results[2].is_some());
}

// =============================================================================
// Error Handling Tests
// =============================================================================

#[tokio::test]
async fn test_async_provider_error_propagation() {
    let provider = FailingAsyncProvider::new("failer", true);

    let result = provider.process("test").await;
    assert!(result.is_err());

    match result.unwrap_err() {
        ProviderError::ExecutionFailed(msg) => {
            assert!(msg.contains("Failed to process"));
            assert!(msg.contains("test"));
        }
        other => panic!("Expected ExecutionFailed, got: {:?}", other),
    }
}

#[tokio::test]
async fn test_timeout_error_message() {
    let error = ProviderError::Timeout(1000);
    let msg = format!("{}", error);

    assert!(msg.contains("1000"));
    assert!(msg.contains("timed out"));
}

// =============================================================================
// CloneableAsyncProvider Tests
// =============================================================================

#[tokio::test]
async fn test_cloneable_async_provider() {
    let provider = SimpleAsyncProvider::new("cloneable").with_extensions(vec![".txt"]);

    // Clone via clone_box
    let boxed: Box<dyn CloneableAsyncProvider> = Box::new(provider.clone());
    let cloned = boxed.clone();

    assert_eq!(boxed.name(), cloned.name());
}

#[tokio::test]
async fn test_cloneable_async_provider_independence() {
    let provider = SimpleAsyncProvider::new("original");
    let boxed: Box<dyn CloneableAsyncProvider> = Box::new(provider);
    let cloned = boxed.clone();

    // Both should process independently
    let result1 = boxed.process("input1").await;
    let result2 = cloned.process("input2").await;

    assert!(result1.is_ok());
    assert!(result2.is_ok());
    assert!(result1.unwrap().contains("input1"));
    assert!(result2.unwrap().contains("input2"));
}

// =============================================================================
// Concurrent Processing Tests
// =============================================================================

#[tokio::test]
async fn test_concurrent_processing() {
    let provider = Arc::new(CountingAsyncProvider::new("concurrent"));

    let mut handles = vec![];
    for i in 0..10 {
        let p = Arc::clone(&provider);
        handles.push(tokio::spawn(async move {
            p.process(&format!("input-{}", i)).await
        }));
    }

    for handle in handles {
        let result = handle.await.unwrap();
        assert!(result.is_ok());
    }

    assert_eq!(provider.count(), 10);
}

#[tokio::test]
async fn test_parallel_providers() {
    let provider1 = SimpleAsyncProvider::new("p1").with_delay(10);
    let provider2 = SimpleAsyncProvider::new("p2").with_delay(10);
    let provider3 = SimpleAsyncProvider::new("p3").with_delay(10);

    let start = std::time::Instant::now();

    let (r1, r2, r3) = tokio::join!(
        provider1.process("a"),
        provider2.process("b"),
        provider3.process("c")
    );

    let elapsed = start.elapsed();

    // All should succeed
    assert!(r1.is_ok());
    assert!(r2.is_ok());
    assert!(r3.is_ok());

    // Should run in parallel (< 30ms total for 3 x 10ms tasks)
    assert!(elapsed < Duration::from_millis(50));
}

// =============================================================================
// Edge Cases
// =============================================================================

#[tokio::test]
async fn test_empty_input_processing() {
    let provider = SimpleAsyncProvider::new("test");

    let result = provider.process("").await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_large_input_processing() {
    let provider = SimpleAsyncProvider::new("test");
    let large_input = "x".repeat(10_000);

    let result = provider.process(&large_input).await;
    assert!(result.is_ok());
    assert!(result.unwrap().len() > 10_000);
}

#[tokio::test]
async fn test_unicode_input_processing() {
    let provider = SimpleAsyncProvider::new("unicode");

    let result = provider.process("Hello 世界 🌍").await;
    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(output.contains("世界"));
    assert!(output.contains("🌍"));
}
