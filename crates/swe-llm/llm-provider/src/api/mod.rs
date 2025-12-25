//! LLM API - Consumer-facing service contract
//!
//! This crate defines the public interface for interacting with LLMs.

mod builder;

use async_trait::async_trait;
use futures::stream::BoxStream;

// Import common types
use crate::common::{
    CompletionRequest, CompletionResponse, LlmResult, ModelInfo, StreamChunk,
};

// Re-export builder
pub use builder::CompletionBuilder;

/// Stream type for completion events
pub type CompletionStream = BoxStream<'static, LlmResult<StreamChunk>>;

/// Main LLM service interface
///
/// This is the primary interface for interacting with LLMs.
/// It abstracts away provider-specific details and provides
/// a unified async API.
///
/// # Example
/// ```ignore
/// let response = service.complete(request).await?;
/// println!("Response: {:?}", response.content);
/// ```
#[async_trait]
pub trait LlmService: Send + Sync {
    /// Complete a request
    async fn complete(&self, request: CompletionRequest) -> LlmResult<CompletionResponse>;

    /// Complete with streaming
    async fn complete_stream(&self, request: CompletionRequest) -> LlmResult<CompletionStream>;

    /// List available models across all providers
    async fn list_models(&self) -> LlmResult<Vec<ModelInfo>>;

    /// Get information about a specific model
    async fn model_info(&self, model: &str) -> LlmResult<ModelInfo>;

    /// Check if a model is available
    fn is_model_available(&self, model: &str) -> bool;

    /// Get names of active providers
    fn providers(&self) -> Vec<String>;
}
