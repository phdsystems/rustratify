//! Voyage AI embedding provider

use std::any::Any;
use async_trait::async_trait;
use embedding_common::{
    Embedding, EmbeddingError, EmbeddingResponse, EmbeddingResult, EmbeddingUsage,
};
use embedding_spi::EmbeddingProvider;
use reqwest::Client;
use serde::{Deserialize, Serialize};

const VOYAGE_API_URL: &str = "https://api.voyageai.com/v1/embeddings";
const DEFAULT_MODEL: &str = "voyage-2";

const VOYAGE_MODELS: &[&str] = &[
    "voyage-code-2",
    "voyage-large-2",
    "voyage-2",
];

/// Voyage AI embedding provider
#[derive(Debug)]
pub struct VoyageEmbeddingProvider {
    client: Client,
    api_key: String,
    model: String,
    dimension: usize,
}

impl VoyageEmbeddingProvider {
    /// Create a new Voyage provider with the given API key
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            model: DEFAULT_MODEL.to_string(),
            dimension: 1024,
        }
    }

    /// Create from environment variable VOYAGE_API_KEY
    pub fn from_env() -> EmbeddingResult<Self> {
        let api_key = std::env::var("VOYAGE_API_KEY").map_err(|_| {
            EmbeddingError::AuthenticationFailed("VOYAGE_API_KEY not set".to_string())
        })?;
        Ok(Self::new(api_key))
    }

    /// Create from env with specific model
    pub fn from_env_with_model(model: &str) -> EmbeddingResult<Self> {
        let mut provider = Self::from_env()?;
        provider.model = model.to_string();
        provider.dimension = match model {
            "voyage-code-2" => 1536,
            _ => 1024,
        };
        Ok(provider)
    }

    fn map_error(status: reqwest::StatusCode, body: &str) -> EmbeddingError {
        match status.as_u16() {
            401 => EmbeddingError::AuthenticationFailed(body.to_string()),
            429 => EmbeddingError::RateLimited { retry_after_ms: None },
            _ => EmbeddingError::ProviderError {
                provider: "voyage".to_string(),
                message: format!("{}: {}", status, body),
            },
        }
    }
}

#[derive(Debug, Serialize)]
struct VoyageRequest<'a> {
    model: &'a str,
    input: Vec<&'a str>,
}

#[derive(Debug, Deserialize)]
struct VoyageResponse {
    data: Vec<VoyageEmbedding>,
    usage: VoyageUsage,
}

#[derive(Debug, Deserialize)]
struct VoyageEmbedding {
    embedding: Vec<f32>,
    index: usize,
}

#[derive(Debug, Deserialize)]
struct VoyageUsage {
    total_tokens: u32,
}

#[async_trait]
impl EmbeddingProvider for VoyageEmbeddingProvider {
    fn name(&self) -> &str {
        "voyage"
    }

    fn dimension(&self) -> usize {
        self.dimension
    }

    fn models(&self) -> &[&str] {
        VOYAGE_MODELS
    }

    fn is_configured(&self) -> bool {
        !self.api_key.is_empty()
    }

    async fn embed(&self, text: &str) -> EmbeddingResult<Vec<f32>> {
        let payload = VoyageRequest {
            model: &self.model,
            input: vec![text],
        };

        let response = self
            .client
            .post(VOYAGE_API_URL)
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

        let api_response: VoyageResponse = response
            .json()
            .await
            .map_err(|e| EmbeddingError::SerializationError(e.to_string()))?;

        api_response
            .data
            .into_iter()
            .next()
            .map(|e| e.embedding)
            .ok_or_else(|| EmbeddingError::ProviderError {
                provider: "voyage".to_string(),
                message: "No embedding in response".to_string(),
            })
    }

    async fn embed_batch(&self, texts: &[&str]) -> EmbeddingResult<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        let payload = VoyageRequest {
            model: &self.model,
            input: texts.to_vec(),
        };

        let response = self
            .client
            .post(VOYAGE_API_URL)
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

        let api_response: VoyageResponse = response
            .json()
            .await
            .map_err(|e| EmbeddingError::SerializationError(e.to_string()))?;

        let mut data = api_response.data;
        data.sort_by_key(|e| e.index);

        Ok(data.into_iter().map(|e| e.embedding).collect())
    }

    async fn embed_with_usage(&self, text: &str) -> EmbeddingResult<EmbeddingResponse> {
        let payload = VoyageRequest {
            model: &self.model,
            input: vec![text],
        };

        let response = self
            .client
            .post(VOYAGE_API_URL)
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

        let api_response: VoyageResponse = response
            .json()
            .await
            .map_err(|e| EmbeddingError::SerializationError(e.to_string()))?;

        let embedding = api_response
            .data
            .into_iter()
            .next()
            .ok_or_else(|| EmbeddingError::ProviderError {
                provider: "voyage".to_string(),
                message: "No embedding in response".to_string(),
            })?;

        Ok(EmbeddingResponse {
            embeddings: vec![Embedding {
                index: embedding.index,
                vector: embedding.embedding,
            }],
            model: self.model.clone(),
            usage: EmbeddingUsage {
                prompt_tokens: api_response.usage.total_tokens,
                total_tokens: api_response.usage.total_tokens,
            },
        })
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
