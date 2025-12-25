//! Shared model types for embedding operations

use serde::{Deserialize, Serialize};

/// Request for generating embeddings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingRequest {
    /// Text input(s) to generate embeddings for
    #[serde(flatten)]
    pub text: EmbeddingInput,
    /// The embedding model to use
    pub model: EmbeddingModel,
    /// Optional dimension size for the embeddings
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimensions: Option<usize>,
}

/// Input text for embedding generation
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EmbeddingInput {
    /// Single text input
    Single { text: String },
    /// Multiple text inputs
    Multiple { texts: Vec<String> },
}

/// Response from embedding generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingResponse {
    /// Generated embeddings
    pub embeddings: Vec<Embedding>,
    /// Model used for generation
    pub model: String,
    /// Token usage information
    pub usage: EmbeddingUsage,
}

/// A single embedding vector
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Embedding {
    /// Index of the embedding in the request
    pub index: usize,
    /// The embedding vector
    pub vector: Vec<f32>,
}

/// Token usage information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingUsage {
    /// Number of tokens in the prompt
    pub prompt_tokens: u32,
    /// Total number of tokens used
    pub total_tokens: u32,
}

/// Supported embedding models
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum EmbeddingModel {
    /// OpenAI text-embedding-3-small model
    #[serde(rename = "text-embedding-3-small")]
    TextEmbedding3Small,
    /// OpenAI text-embedding-3-large model
    #[serde(rename = "text-embedding-3-large")]
    TextEmbedding3Large,
    /// OpenAI text-embedding-ada-002 model (legacy)
    #[serde(rename = "text-embedding-ada-002")]
    TextEmbeddingAda002,
    /// Voyage AI voyage-code-2 model
    #[serde(rename = "voyage-code-2")]
    VoyageCode2,
    /// Voyage AI voyage-large-2 model
    #[serde(rename = "voyage-large-2")]
    VoyageLarge2,
    /// Cohere embed-english-v3.0 model
    #[serde(rename = "embed-english-v3.0")]
    CohereEmbedEnglishV3,
    /// Custom model name
    Custom(String),
}

impl EmbeddingModel {
    /// Get the string representation of the model
    pub fn as_str(&self) -> &str {
        match self {
            EmbeddingModel::TextEmbedding3Small => "text-embedding-3-small",
            EmbeddingModel::TextEmbedding3Large => "text-embedding-3-large",
            EmbeddingModel::TextEmbeddingAda002 => "text-embedding-ada-002",
            EmbeddingModel::VoyageCode2 => "voyage-code-2",
            EmbeddingModel::VoyageLarge2 => "voyage-large-2",
            EmbeddingModel::CohereEmbedEnglishV3 => "embed-english-v3.0",
            EmbeddingModel::Custom(name) => name,
        }
    }
}

/// Configuration for embedding generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingConfig {
    /// The embedding model to use
    pub model: EmbeddingModel,
    /// Optional dimension size for the embeddings
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimensions: Option<usize>,
    /// Optional API key for authentication
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    /// Optional base URL for the API endpoint
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    /// Optional timeout in milliseconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
}

impl EmbeddingConfig {
    /// Create a new embedding configuration with the specified model
    pub fn new(model: EmbeddingModel) -> Self {
        Self {
            model,
            dimensions: None,
            api_key: None,
            base_url: None,
            timeout_ms: None,
        }
    }

    /// Set the dimensions for the embeddings
    pub fn with_dimensions(mut self, dimensions: usize) -> Self {
        self.dimensions = Some(dimensions);
        self
    }

    /// Set the API key for authentication
    pub fn with_api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// Set the base URL for the API endpoint
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// Set the timeout in milliseconds
    pub fn with_timeout_ms(mut self, timeout_ms: u64) -> Self {
        self.timeout_ms = Some(timeout_ms);
        self
    }
}
