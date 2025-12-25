//! Embedding API - Consumer-facing service contract

use async_trait::async_trait;

pub use embedding_common::*;

/// Main embedding service interface
///
/// This is the primary interface for generating embeddings.
/// It abstracts away provider-specific details.
#[async_trait]
pub trait EmbeddingService: Send + Sync {
    /// Generate embedding for a single text
    async fn embed(&self, text: &str) -> EmbeddingResult<Vec<f32>>;

    /// Generate embeddings for multiple texts (batch)
    async fn embed_batch(&self, texts: &[&str]) -> EmbeddingResult<Vec<Vec<f32>>>;

    /// Generate embedding with full response including usage stats
    async fn embed_with_usage(&self, text: &str) -> EmbeddingResult<EmbeddingResponse>;

    /// Get the embedding dimension
    fn dimension(&self) -> usize;

    /// Get the model being used
    fn model(&self) -> &str;

    /// Get provider name
    fn provider(&self) -> &str;

    /// Calculate cosine similarity between two vectors
    ///
    /// Note: This is a utility function that doesn't require an instance.
    /// Use the standalone `swe_embedding::cosine_similarity` function for dyn-compatible code.
    fn cosine_similarity(a: &[f32], b: &[f32]) -> f32
    where
        Self: Sized,
    {
        let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

        if norm_a == 0.0 || norm_b == 0.0 {
            0.0
        } else {
            dot / (norm_a * norm_b)
        }
    }
}
