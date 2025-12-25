//! Cohere embedding provider

use std::any::Any;
use async_trait::async_trait;
use embedding_common::{
    Embedding, EmbeddingError, EmbeddingResponse, EmbeddingResult, EmbeddingUsage,
};
use embedding_spi::EmbeddingProvider;
use reqwest::Client;
use serde::{Deserialize, Serialize};

const COHERE_API_URL: &str = "https://api.cohere.ai/v1/embed";
const DEFAULT_MODEL: &str = "embed-english-v3.0";

const COHERE_MODELS: &[&str] = &[
    "embed-english-v3.0",
    "embed-multilingual-v3.0",
];

/// Cohere embedding provider
#[derive(Debug)]
pub struct CohereEmbeddingProvider {
    client: Client,
    api_key: String,
    model: String,
}

impl CohereEmbeddingProvider {
    /// Create a new Cohere provider with the given API key
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            model: DEFAULT_MODEL.to_string(),
        }
    }

    /// Create from environment variable COHERE_API_KEY
    pub fn from_env() -> EmbeddingResult<Self> {
        let api_key = std::env::var("COHERE_API_KEY").map_err(|_| {
            EmbeddingError::AuthenticationFailed("COHERE_API_KEY not set".to_string())
        })?;
        Ok(Self::new(api_key))
    }

    /// Create from env with specific model
    pub fn from_env_with_model(model: &str) -> EmbeddingResult<Self> {
        let mut provider = Self::from_env()?;
        provider.model = model.to_string();
        Ok(provider)
    }

    fn map_error(status: reqwest::StatusCode, body: &str) -> EmbeddingError {
        match status.as_u16() {
            401 => EmbeddingError::AuthenticationFailed(body.to_string()),
            429 => EmbeddingError::RateLimited { retry_after_ms: None },
            _ => EmbeddingError::ProviderError {
                provider: "cohere".to_string(),
                message: format!("{}: {}", status, body),
            },
        }
    }
}

#[derive(Debug, Serialize)]
struct CohereRequest<'a> {
    model: &'a str,
    texts: Vec<&'a str>,
    input_type: &'a str,
}

#[derive(Debug, Deserialize)]
struct CohereResponse {
    embeddings: Vec<Vec<f32>>,
    meta: CohereMeta,
}

#[derive(Debug, Deserialize)]
struct CohereMeta {
    billed_units: CohereUnits,
}

#[derive(Debug, Deserialize)]
struct CohereUnits {
    input_tokens: u32,
}

#[async_trait]
impl EmbeddingProvider for CohereEmbeddingProvider {
    fn name(&self) -> &str {
        "cohere"
    }

    fn dimension(&self) -> usize {
        1024 // Cohere v3 models output 1024 dimensions
    }

    fn models(&self) -> &[&str] {
        COHERE_MODELS
    }

    fn is_configured(&self) -> bool {
        !self.api_key.is_empty()
    }

    async fn embed(&self, text: &str) -> EmbeddingResult<Vec<f32>> {
        let payload = CohereRequest {
            model: &self.model,
            texts: vec![text],
            input_type: "search_document",
        };

        let response = self
            .client
            .post(COHERE_API_URL)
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

        let api_response: CohereResponse = response
            .json()
            .await
            .map_err(|e| EmbeddingError::SerializationError(e.to_string()))?;

        api_response
            .embeddings
            .into_iter()
            .next()
            .ok_or_else(|| EmbeddingError::ProviderError {
                provider: "cohere".to_string(),
                message: "No embedding in response".to_string(),
            })
    }

    async fn embed_batch(&self, texts: &[&str]) -> EmbeddingResult<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        let payload = CohereRequest {
            model: &self.model,
            texts: texts.to_vec(),
            input_type: "search_document",
        };

        let response = self
            .client
            .post(COHERE_API_URL)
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

        let api_response: CohereResponse = response
            .json()
            .await
            .map_err(|e| EmbeddingError::SerializationError(e.to_string()))?;

        Ok(api_response.embeddings)
    }

    async fn embed_with_usage(&self, text: &str) -> EmbeddingResult<EmbeddingResponse> {
        let payload = CohereRequest {
            model: &self.model,
            texts: vec![text],
            input_type: "search_document",
        };

        let response = self
            .client
            .post(COHERE_API_URL)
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

        let api_response: CohereResponse = response
            .json()
            .await
            .map_err(|e| EmbeddingError::SerializationError(e.to_string()))?;

        let embedding = api_response
            .embeddings
            .into_iter()
            .next()
            .ok_or_else(|| EmbeddingError::ProviderError {
                provider: "cohere".to_string(),
                message: "No embedding in response".to_string(),
            })?;

        Ok(EmbeddingResponse {
            embeddings: vec![Embedding {
                index: 0,
                vector: embedding,
            }],
            model: self.model.clone(),
            usage: EmbeddingUsage {
                prompt_tokens: api_response.meta.billed_units.input_tokens,
                total_tokens: api_response.meta.billed_units.input_tokens,
            },
        })
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
