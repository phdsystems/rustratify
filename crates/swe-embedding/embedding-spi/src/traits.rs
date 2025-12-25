//! Provider traits for embedding implementations

use crate::{EmbeddingResponse, EmbeddingResult};
use std::any::Any;

/// Async embedding provider trait
///
/// This trait defines the contract that all embedding backend providers must implement.
/// Implementations provide embedding generation from specific backends such as:
///
/// - OpenAI (text-embedding-ada-002, text-embedding-3-small, etc.)
/// - Voyage AI (voyage-2, voyage-code-2, etc.)
/// - Cohere (embed-english-v3.0, embed-multilingual-v3.0, etc.)
/// - Local models (sentence-transformers, etc.)
#[async_trait::async_trait]
pub trait EmbeddingProvider: Send + Sync + std::fmt::Debug {
    /// Get the provider name (e.g., "openai", "voyage", "cohere")
    fn name(&self) -> &str;

    /// Get the embedding dimension for the current model
    fn dimension(&self) -> usize;

    /// Get list of supported model IDs
    fn models(&self) -> &[&str];

    /// Check if provider supports the given model
    fn supports(&self, model: &str) -> bool {
        self.models().iter().any(|m| *m == model)
    }

    /// Check if provider is configured and ready
    fn is_configured(&self) -> bool;

    /// Generate embedding for a single text
    async fn embed(&self, text: &str) -> EmbeddingResult<Vec<f32>>;

    /// Generate embeddings for multiple texts (batch)
    async fn embed_batch(&self, texts: &[&str]) -> EmbeddingResult<Vec<Vec<f32>>>;

    /// Generate embedding with full response including usage
    async fn embed_with_usage(&self, text: &str) -> EmbeddingResult<EmbeddingResponse>;

    /// Downcast support for provider-specific functionality
    fn as_any(&self) -> &dyn Any;
}
