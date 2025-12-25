//! OpenAI embedding provider

use std::any::Any;
use async_trait::async_trait;
use embedding_common::{
    Embedding, EmbeddingError, EmbeddingResponse, EmbeddingResult, EmbeddingUsage,
};
use embedding_spi::EmbeddingProvider;
use reqwest::Client;
use serde::{Deserialize, Serialize};

const OPENAI_API_URL: &str = "https://api.openai.com/v1/embeddings";
const DEFAULT_MODEL: &str = "text-embedding-3-small";

const OPENAI_MODELS: &[&str] = &[
    "text-embedding-3-small",
    "text-embedding-3-large",
    "text-embedding-ada-002",
];

/// OpenAI embedding provider
#[derive(Debug)]
pub struct OpenAiEmbeddingProvider {
    client: Client,
    api_key: String,
    model: String,
    dimension: usize,
}

impl OpenAiEmbeddingProvider {
    /// Create a new OpenAI provider with the given API key
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            model: DEFAULT_MODEL.to_string(),
            dimension: 1536,
        }
    }

    /// Create a new OpenAI provider from environment variable OPENAI_API_KEY
    pub fn from_env() -> EmbeddingResult<Self> {
        let api_key = std::env::var("OPENAI_API_KEY").map_err(|_| {
            EmbeddingError::AuthenticationFailed("OPENAI_API_KEY not set".to_string())
        })?;
        Ok(Self::new(api_key))
    }

    /// Create from env with specific model
    pub fn from_env_with_model(model: &str) -> EmbeddingResult<Self> {
        let mut provider = Self::from_env()?;
        provider.model = model.to_string();
        provider.dimension = match model {
            "text-embedding-3-large" => 3072,
            _ => 1536,
        };
        Ok(provider)
    }

    fn map_error(status: reqwest::StatusCode, body: &str) -> EmbeddingError {
        match status.as_u16() {
            401 => EmbeddingError::AuthenticationFailed(body.to_string()),
            429 => EmbeddingError::RateLimited { retry_after_ms: None },
            _ => EmbeddingError::ProviderError {
                provider: "openai".to_string(),
                message: format!("{}: {}", status, body),
            },
        }
    }
}

#[derive(Debug, Serialize)]
struct OpenAiRequest<'a> {
    model: &'a str,
    input: OpenAiInput<'a>,
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
enum OpenAiInput<'a> {
    Single(&'a str),
    Batch(Vec<&'a str>),
}

#[derive(Debug, Deserialize)]
struct OpenAiResponse {
    data: Vec<OpenAiEmbedding>,
    usage: OpenAiUsage,
}

#[derive(Debug, Deserialize)]
struct OpenAiEmbedding {
    embedding: Vec<f32>,
    index: usize,
}

#[derive(Debug, Deserialize)]
struct OpenAiUsage {
    prompt_tokens: u32,
    total_tokens: u32,
}

#[async_trait]
impl EmbeddingProvider for OpenAiEmbeddingProvider {
    fn name(&self) -> &str {
        "openai"
    }

    fn dimension(&self) -> usize {
        self.dimension
    }

    fn models(&self) -> &[&str] {
        OPENAI_MODELS
    }

    fn is_configured(&self) -> bool {
        !self.api_key.is_empty()
    }

    async fn embed(&self, text: &str) -> EmbeddingResult<Vec<f32>> {
        let payload = OpenAiRequest {
            model: &self.model,
            input: OpenAiInput::Single(text),
        };

        let response = self
            .client
            .post(OPENAI_API_URL)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&payload)
            .send()
            .await
            .map_err(|e| EmbeddingError::NetworkError(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(Self::map_error(status, &body));
        }

        let api_response: OpenAiResponse = response
            .json()
            .await
            .map_err(|e| EmbeddingError::SerializationError(e.to_string()))?;

        api_response
            .data
            .into_iter()
            .next()
            .map(|e| e.embedding)
            .ok_or_else(|| EmbeddingError::ProviderError {
                provider: "openai".to_string(),
                message: "No embedding in response".to_string(),
            })
    }

    async fn embed_batch(&self, texts: &[&str]) -> EmbeddingResult<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        let payload = OpenAiRequest {
            model: &self.model,
            input: OpenAiInput::Batch(texts.to_vec()),
        };

        let response = self
            .client
            .post(OPENAI_API_URL)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&payload)
            .send()
            .await
            .map_err(|e| EmbeddingError::NetworkError(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(Self::map_error(status, &body));
        }

        let api_response: OpenAiResponse = response
            .json()
            .await
            .map_err(|e| EmbeddingError::SerializationError(e.to_string()))?;

        // Sort by index to maintain order
        let mut data = api_response.data;
        data.sort_by_key(|e| e.index);

        Ok(data.into_iter().map(|e| e.embedding).collect())
    }

    async fn embed_with_usage(&self, text: &str) -> EmbeddingResult<EmbeddingResponse> {
        let payload = OpenAiRequest {
            model: &self.model,
            input: OpenAiInput::Single(text),
        };

        let response = self
            .client
            .post(OPENAI_API_URL)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&payload)
            .send()
            .await
            .map_err(|e| EmbeddingError::NetworkError(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(Self::map_error(status, &body));
        }

        let api_response: OpenAiResponse = response
            .json()
            .await
            .map_err(|e| EmbeddingError::SerializationError(e.to_string()))?;

        let embedding = api_response
            .data
            .into_iter()
            .next()
            .ok_or_else(|| EmbeddingError::ProviderError {
                provider: "openai".to_string(),
                message: "No embedding in response".to_string(),
            })?;

        Ok(EmbeddingResponse {
            embeddings: vec![Embedding {
                index: embedding.index,
                vector: embedding.embedding,
            }],
            model: self.model.clone(),
            usage: EmbeddingUsage {
                prompt_tokens: api_response.usage.prompt_tokens,
                total_tokens: api_response.usage.total_tokens,
            },
        })
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
