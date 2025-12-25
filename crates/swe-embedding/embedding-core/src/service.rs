//! Default embedding service implementation

use async_trait::async_trait;
use embedding_api::EmbeddingService;
use embedding_common::{EmbeddingResponse, EmbeddingResult};
use embedding_spi::EmbeddingProvider;

/// Default implementation of EmbeddingService that wraps a single provider
pub struct DefaultEmbeddingService<P: EmbeddingProvider> {
    provider: P,
}

impl<P: EmbeddingProvider> DefaultEmbeddingService<P> {
    /// Create a new service with the given provider
    pub fn new(provider: P) -> Self {
        Self { provider }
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
        self.provider.embed(text).await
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
