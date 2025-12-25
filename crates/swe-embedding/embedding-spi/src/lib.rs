//! Embedding SPI - Provider traits for embedding backends
//!
//! This crate defines the Service Provider Interface (SPI) for embedding backends.
//! It sits between the consumer-facing API (embedding-api) and concrete implementations
//! (embedding-impl) in the SEA (Service-Adapter-Provider) architecture.
//!
//! # Architecture
//!
//! The SPI layer defines traits that backend providers must implement:
//!
//! ```text
//! Layer 1 (API)  -> EmbeddingService trait (consumer interface)
//! Layer 2 (SPI)  -> EmbeddingProvider trait (provider interface) ← This crate
//! Layer 3 (Impl) -> OpenAIProvider, VoyageProvider, etc.
//! ```
//!
//! # Example Implementation
//!
//! ```ignore
//! use embedding_spi::{EmbeddingProvider, EmbeddingResult, EmbeddingResponse};
//! use async_trait::async_trait;
//!
//! #[derive(Debug)]
//! pub struct MyProvider {
//!     model: String,
//!     dimension: usize,
//! }
//!
//! #[async_trait]
//! impl EmbeddingProvider for MyProvider {
//!     fn name(&self) -> &str {
//!         "my-provider"
//!     }
//!
//!     fn dimension(&self) -> usize {
//!         self.dimension
//!     }
//!
//!     fn models(&self) -> &[&str] {
//!         &["model-v1", "model-v2"]
//!     }
//!
//!     fn is_configured(&self) -> bool {
//!         true
//!     }
//!
//!     async fn embed(&self, text: &str) -> EmbeddingResult<Vec<f32>> {
//!         // Implementation here
//!         todo!()
//!     }
//!
//!     async fn embed_batch(&self, texts: &[&str]) -> EmbeddingResult<Vec<Vec<f32>>> {
//!         // Implementation here
//!         todo!()
//!     }
//!
//!     async fn embed_with_usage(&self, text: &str) -> EmbeddingResult<EmbeddingResponse> {
//!         // Implementation here
//!         todo!()
//!     }
//!
//!     fn as_any(&self) -> &dyn std::any::Any {
//!         self
//!     }
//! }
//! ```

use std::any::Any;

pub use embedding_common::*;

/// Async embedding provider trait
///
/// This trait defines the contract that all embedding backend providers must implement.
/// Implementations provide embedding generation from specific backends such as:
///
/// - OpenAI (text-embedding-ada-002, text-embedding-3-small, etc.)
/// - Voyage AI (voyage-2, voyage-code-2, etc.)
/// - Cohere (embed-english-v3.0, embed-multilingual-v3.0, etc.)
/// - Local models (sentence-transformers, etc.)
///
/// # Design Principles
///
/// - **Async-first**: All embedding operations are async to support efficient I/O
/// - **Batch support**: Providers should optimize batch operations when possible
/// - **Downcast support**: The `as_any()` method enables type-safe downcasting for
///   provider-specific functionality
/// - **Configuration checking**: The `is_configured()` method allows checking if
///   required credentials and settings are present
///
/// # Thread Safety
///
/// Implementations must be `Send + Sync` to allow usage across thread boundaries
/// in async contexts.
#[async_trait::async_trait]
pub trait EmbeddingProvider: Send + Sync + std::fmt::Debug {
    /// Get the provider name (e.g., "openai", "voyage", "cohere")
    ///
    /// This should be a stable, lowercase identifier for the provider.
    /// It may be used for logging, metrics, and provider selection.
    fn name(&self) -> &str;

    /// Get the embedding dimension for the current model
    ///
    /// This returns the dimensionality of the embedding vectors produced
    /// by this provider. For example:
    /// - OpenAI text-embedding-ada-002: 1536
    /// - OpenAI text-embedding-3-small: 1536
    /// - Voyage voyage-2: 1024
    fn dimension(&self) -> usize;

    /// Get list of supported model IDs
    ///
    /// Returns a slice of model identifiers that this provider supports.
    /// These should match the model names used by the underlying API.
    fn models(&self) -> &[&str];

    /// Check if provider supports the given model
    ///
    /// Default implementation checks if the model is in the `models()` list.
    /// Can be overridden for more sophisticated model matching.
    fn supports(&self, model: &str) -> bool {
        self.models().iter().any(|m| *m == model)
    }

    /// Check if provider is configured and ready
    ///
    /// Returns `true` if the provider has all required configuration
    /// (API keys, endpoints, etc.) and is ready to process requests.
    ///
    /// This allows graceful degradation when providers are not configured
    /// rather than failing at request time.
    fn is_configured(&self) -> bool;

    /// Generate embedding for a single text
    ///
    /// # Arguments
    ///
    /// * `text` - The input text to embed
    ///
    /// # Returns
    ///
    /// A vector of f32 values representing the embedding, or an error.
    ///
    /// # Errors
    ///
    /// Returns `EmbeddingError` if:
    /// - The provider is not configured
    /// - The API request fails
    /// - The input exceeds model limits
    /// - Network or authentication issues occur
    async fn embed(&self, text: &str) -> EmbeddingResult<Vec<f32>>;

    /// Generate embeddings for multiple texts (batch)
    ///
    /// Implementations should optimize batch requests when the underlying
    /// API supports it. For APIs without native batch support, this may
    /// fall back to sequential or concurrent individual requests.
    ///
    /// # Arguments
    ///
    /// * `texts` - Slice of text strings to embed
    ///
    /// # Returns
    ///
    /// A vector of embedding vectors, one per input text, or an error.
    /// The order of embeddings matches the order of input texts.
    ///
    /// # Errors
    ///
    /// Same error conditions as `embed()`, plus batch-specific limits
    /// (e.g., maximum batch size).
    async fn embed_batch(&self, texts: &[&str]) -> EmbeddingResult<Vec<Vec<f32>>>;

    /// Generate embedding with full response including usage
    ///
    /// This method returns not just the embedding vector, but also
    /// metadata about the request such as token usage and timing.
    ///
    /// # Arguments
    ///
    /// * `text` - The input text to embed
    ///
    /// # Returns
    ///
    /// An `EmbeddingResponse` containing the embedding and usage statistics,
    /// or an error.
    ///
    /// # Errors
    ///
    /// Same error conditions as `embed()`.
    async fn embed_with_usage(&self, text: &str) -> EmbeddingResult<EmbeddingResponse>;

    /// Downcast support for provider-specific functionality
    ///
    /// This enables type-safe downcasting to access provider-specific
    /// methods or configuration. For example:
    ///
    /// ```ignore
    /// if let Some(openai) = provider.as_any().downcast_ref::<OpenAIProvider>() {
    ///     // Access OpenAI-specific methods
    /// }
    /// ```
    fn as_any(&self) -> &dyn Any;
}
