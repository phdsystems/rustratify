//! Default embedding service implementation

use async_trait::async_trait;
use embedding_api::EmbeddingService;
use embedding_spi::{EmbeddingError, EmbeddingProvider, EmbeddingResponse, EmbeddingResult};
use rustboot_macros::retry;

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
        Self::embed_with_retry(&self.provider, text, self.max_retries).await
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

impl<P: EmbeddingProvider> DefaultEmbeddingService<P> {
    #[retry(max_attempts_param = "max_retries", delay = 100, max_delay = 10000, retryable = true, name = "embedding.generate")]
    async fn embed_with_retry(
        provider: &P,
        text: &str,
        max_retries: usize,
    ) -> Result<Vec<f32>, EmbeddingError> {
        provider.embed(text).await
    }
}
