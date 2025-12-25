//! Default embedding service implementation

use async_trait::async_trait;
use embedding_api::EmbeddingService;
use embedding_spi::{EmbeddingProvider, EmbeddingResponse, EmbeddingResult};
use rustboot_error::RetryableError;
use rustboot_resilience::ExponentialBackoff;
use std::time::Duration;

/// Default implementation of EmbeddingService that wraps a single provider
pub struct DefaultEmbeddingService<P: EmbeddingProvider> {
    provider: P,
    max_retries: usize,
}

impl<P: EmbeddingProvider> DefaultEmbeddingService<P> {
    /// Create a new service with the given provider
    pub fn new(provider: P) -> Self {
        Self {
            provider,
            max_retries: 3,
        }
    }

    /// Set the maximum number of retries
    pub fn with_max_retries(mut self, max_retries: usize) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// Get reference to the underlying provider
    pub fn provider(&self) -> &P {
        &self.provider
    }
}

#[async_trait]
impl<P: EmbeddingProvider> EmbeddingService for DefaultEmbeddingService<P> {
    async fn embed(&self, text: &str) -> EmbeddingResult<Vec<f32>> {
        tracing::debug!(provider = %self.provider.name(), "Generating embedding");

        // Use rustboot-resilience for retry with retryability check
        let mut attempts = 0;
        let backoff = ExponentialBackoff::new(
            Duration::from_millis(100),
            Duration::from_secs(10),
            2.0,
        );

        loop {
            match self.provider.embed(text).await {
                Ok(response) => return Ok(response),
                Err(error) => {
                    attempts += 1;

                    if !error.is_retryable() {
                        tracing::debug!("Non-retryable error: {}", error);
                        return Err(error);
                    }

                    if attempts >= self.max_retries {
                        tracing::warn!("Max retries ({}) exceeded for embedding", self.max_retries);
                        return Err(error);
                    }

                    let delay = error.retry_after_ms()
                        .map(Duration::from_millis)
                        .unwrap_or_else(|| backoff.next_delay(attempts));

                    tracing::info!(
                        "Retrying embedding (attempt {}/{}) after {:?}: {}",
                        attempts, self.max_retries, delay, error
                    );
                    tokio::time::sleep(delay).await;
                }
            }
        }
    }

    async fn embed_batch(&self, texts: &[&str]) -> EmbeddingResult<Vec<Vec<f32>>> {
        tracing::debug!(provider = %self.provider.name(), count = texts.len(), "Generating batch embeddings");
        self.provider.embed_batch(texts).await
    }

    async fn embed_with_usage(&self, text: &str) -> EmbeddingResult<EmbeddingResponse> {
        tracing::debug!(provider = %self.provider.name(), "Generating embedding with usage");
        self.provider.embed_with_usage(text).await
    }

    fn dimension(&self) -> usize {
        self.provider.dimension()
    }

    fn model(&self) -> &str {
        self.provider.models().first().copied().unwrap_or("unknown")
    }

    fn provider(&self) -> &str {
        self.provider.name()
    }
}
