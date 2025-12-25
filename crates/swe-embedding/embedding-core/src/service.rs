//! Default embedding service implementation

use async_trait::async_trait;
use embedding_api::EmbeddingService;
use embedding_spi::{EmbeddingError, EmbeddingProvider, EmbeddingResponse, EmbeddingResult};
use rustboot_macros::retry;
use rustboot_resilience::RetryConfig;

/// Default implementation of EmbeddingService that wraps a single provider
pub struct DefaultEmbeddingService<P: EmbeddingProvider> {
    provider: P,
    retry_config: RetryConfig,
}

impl<P: EmbeddingProvider> DefaultEmbeddingService<P> {
    /// Create a new service with the given provider
    pub fn new(provider: P) -> Self {
        Self {
            provider,
            retry_config: RetryConfig::default(),
        }
    }

    /// Set the retry configuration
    pub fn with_retry_config(mut self, config: RetryConfig) -> Self {
        self.retry_config = config;
        self
    }

    /// Get reference to the underlying provider
    pub fn provider(&self) -> &P {
        &self.provider
    }

    /// Get reference to the retry configuration
    pub fn retry_config(&self) -> &RetryConfig {
        &self.retry_config
    }
}

#[async_trait]
impl<P: EmbeddingProvider> EmbeddingService for DefaultEmbeddingService<P> {
    async fn embed(&self, text: &str) -> EmbeddingResult<Vec<f32>> {
        tracing::debug!(provider = %self.provider.name(), "Generating embedding");
        Self::embed_with_retry(&self.provider, text, &self.retry_config).await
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
    #[retry(config_param = "config", retryable = true, name = "embedding.generate")]
    async fn embed_with_retry(
        provider: &P,
        text: &str,
        config: &RetryConfig,
    ) -> Result<Vec<f32>, EmbeddingError> {
        provider.embed(text).await
    }
}
