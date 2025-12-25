//! LLM SPI - Provider traits for LLM backends
//!
//! This module defines the contracts that LLM provider implementations must satisfy.

use std::any::Any;
use futures::stream::BoxStream;

// Import types from spi modules
use super::{CompletionRequest, CompletionResponse, LlmResult, ModelInfo, StreamChunk};

/// Synchronous LLM provider trait
///
/// Use this for providers that have blocking APIs (e.g., local llama.cpp bindings).
///
/// # Thread Safety
///
/// Implementations must be `Send + Sync` to allow usage across thread boundaries.
pub trait LlmProvider: Send + Sync + std::fmt::Debug {
    /// Get the provider name (e.g., "openai", "anthropic")
    fn name(&self) -> &str;

    /// Get list of supported model IDs
    fn models(&self) -> &[&str];

    /// Check if provider supports the given model
    fn supports(&self, model: &str) -> bool {
        self.models().iter().any(|m| *m == model || model.starts_with(m))
    }

    /// Get model information
    fn model_info(&self, model: &str) -> Option<ModelInfo>;

    /// Check if provider is configured and ready
    fn is_configured(&self) -> bool;

    /// Complete a request (blocking)
    fn complete(&self, request: &CompletionRequest) -> LlmResult<CompletionResponse>;

    /// Complete with streaming (returns sync iterator)
    fn complete_stream(&self, request: &CompletionRequest)
        -> LlmResult<Box<dyn Iterator<Item = LlmResult<StreamChunk>> + Send>>;

    /// Downcast support for type-specific operations
    fn as_any(&self) -> &dyn Any;
}

/// Asynchronous LLM provider trait
///
/// Use this for providers with async/HTTP-based APIs (e.g., OpenAI, Anthropic).
///
/// # Thread Safety
///
/// Implementations must be `Send + Sync` to allow usage across async runtime boundaries.
#[async_trait::async_trait]
pub trait AsyncLlmProvider: Send + Sync + std::fmt::Debug {
    /// Get the provider name
    fn name(&self) -> &str;

    /// Get list of supported model IDs
    fn models(&self) -> &[&str];

    /// Check if provider supports the given model
    fn supports(&self, model: &str) -> bool {
        self.models().iter().any(|m| *m == model || model.starts_with(m))
    }

    /// Get model information
    fn model_info(&self, model: &str) -> Option<ModelInfo>;

    /// Check if provider is configured and ready
    fn is_configured(&self) -> bool;

    /// Complete a request asynchronously
    async fn complete(&self, request: &CompletionRequest) -> LlmResult<CompletionResponse>;

    /// Complete with streaming (returns async stream)
    fn complete_stream(&self, request: &CompletionRequest)
        -> BoxStream<'static, LlmResult<StreamChunk>>;

    /// Downcast support
    fn as_any(&self) -> &dyn Any;
}
