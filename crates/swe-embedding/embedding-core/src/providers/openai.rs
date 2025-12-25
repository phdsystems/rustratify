//! OpenAI embedding provider

use std::any::Any;
use async_trait::async_trait;
use embedding_spi::{
    embedding_from_env, embedding_json_response, embedding_post_json, embedding_provider_error,
    map_embedding_error, Embedding, EmbeddingProvider, EmbeddingResponse, EmbeddingResult,
    EmbeddingUsage,
};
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

    embedding_from_env!("OPENAI_API_KEY");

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

    map_embedding_error!("openai");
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

        let response = embedding_post_json!(self.client, OPENAI_API_URL, self.api_key, payload)?;

        let api_response = embedding_json_response!(response, OpenAiResponse);

        api_response
            .data
            .into_iter()
            .next()
            .map(|e| e.embedding)
            .ok_or_else(|| embedding_provider_error!("openai", "No embedding in response"))
    }

    async fn embed_batch(&self, texts: &[&str]) -> EmbeddingResult<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        let payload = OpenAiRequest {
            model: &self.model,
            input: OpenAiInput::Batch(texts.to_vec()),
        };

        let response = embedding_post_json!(self.client, OPENAI_API_URL, self.api_key, payload)?;

        let api_response = embedding_json_response!(response, OpenAiResponse);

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

        let response = embedding_post_json!(self.client, OPENAI_API_URL, self.api_key, payload)?;

        let api_response = embedding_json_response!(response, OpenAiResponse);

        let embedding = api_response
            .data
            .into_iter()
            .next()
            .ok_or_else(|| embedding_provider_error!("openai", "No embedding in response"))?;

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
