//! Anthropic provider implementation

use async_trait::async_trait;
use futures::stream::{self, BoxStream};
use crate::common::{
    CompletionRequest, CompletionResponse, FinishReason, LlmError, LlmResult, Message,
    MessageContent, ModelInfo, ProviderConfig, Role, TokenUsage, StreamChunk, StreamDelta,
};
use crate::spi::AsyncLlmProvider;
use reqwest::{header, Client};
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::time::Duration;
use tracing::{debug, warn};

const DEFAULT_BASE_URL: &str = "https://api.anthropic.com/v1";
const ANTHROPIC_VERSION: &str = "2023-06-01";

/// Anthropic provider implementation
#[derive(Debug)]
pub struct AnthropicProvider {
    client: Client,
    api_key: String,
    base_url: String,
}

impl AnthropicProvider {
    /// Create a new Anthropic provider from environment
    ///
    /// Reads ANTHROPIC_API_KEY from environment
    pub fn from_env() -> LlmResult<Self> {
        let api_key = std::env::var("ANTHROPIC_API_KEY").map_err(|_| {
            LlmError::AuthenticationFailed("ANTHROPIC_API_KEY not set".to_string())
        })?;

        let base_url = std::env::var("ANTHROPIC_BASE_URL")
            .unwrap_or_else(|_| DEFAULT_BASE_URL.to_string());

        Ok(Self::new(ProviderConfig {
            name: "anthropic".to_string(),
            api_key: Some(api_key),
            base_url: Some(base_url),
            timeout_ms: 60_000,
            max_retries: 3,
            extra: Default::default(),
        }))
    }

    /// Create a new Anthropic provider with explicit configuration
    pub fn new(config: ProviderConfig) -> Self {
        let api_key = config.api_key.clone().unwrap_or_default();
        let base_url = config
            .base_url
            .clone()
            .unwrap_or_else(|| DEFAULT_BASE_URL.to_string());

        let timeout = Duration::from_millis(config.timeout_ms);
        let client = Client::builder()
            .timeout(timeout)
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            api_key,
            base_url,
        }
    }

    /// Convert our Message format to Anthropic format
    /// Anthropic puts system messages in a separate field
    fn convert_messages(&self, messages: &[Message]) -> (Option<String>, Vec<AnthropicMessage>) {
        let mut system_message = None;
        let mut anthropic_messages = Vec::new();

        for msg in messages {
            match msg.role {
                Role::System => {
                    if let MessageContent::Text(text) = &msg.content {
                        system_message = Some(text.clone());
                    }
                }
                Role::User | Role::Assistant => {
                    let content = match &msg.content {
                        MessageContent::Text(text) => text.clone(),
                        MessageContent::Parts(_) => {
                            // For now, flatten to text. TODO: Support multimodal content
                            warn!("Multimodal content not yet fully supported");
                            String::new()
                        }
                    };

                    anthropic_messages.push(AnthropicMessage {
                        role: match msg.role {
                            Role::User => "user".to_string(),
                            Role::Assistant => "assistant".to_string(),
                            _ => "user".to_string(),
                        },
                        content,
                    });
                }
                Role::Tool => {
                    warn!("Tool messages not yet supported for Anthropic");
                }
            }
        }

        (system_message, anthropic_messages)
    }

    /// Convert Anthropic response to our format
    fn convert_response(&self, model: &str, response: AnthropicResponse) -> CompletionResponse {
        let content = response
            .content
            .first()
            .and_then(|c| match c {
                AnthropicContent::Text { text } => Some(text.clone()),
            });

        let finish_reason = match response.stop_reason.as_deref() {
            Some("end_turn") => FinishReason::Stop,
            Some("max_tokens") => FinishReason::Length,
            Some("stop_sequence") => FinishReason::Stop,
            _ => FinishReason::Error,
        };

        CompletionResponse {
            id: response.id,
            model: model.to_string(),
            content,
            tool_calls: Vec::new(), // TODO: Support tool calls
            finish_reason,
            usage: TokenUsage {
                prompt_tokens: response.usage.input_tokens,
                completion_tokens: response.usage.output_tokens,
                total_tokens: response.usage.input_tokens + response.usage.output_tokens,
            },
        }
    }

    /// Map HTTP status to LlmError
    fn map_error(&self, status: reqwest::StatusCode, body: &str) -> LlmError {
        match status.as_u16() {
            401 => LlmError::AuthenticationFailed(body.to_string()),
            429 => LlmError::RateLimited {
                retry_after_ms: None,
            },
            400 => LlmError::InvalidRequest(body.to_string()),
            500..=599 => LlmError::ProviderError {
                provider: "anthropic".to_string(),
                message: body.to_string(),
            },
            _ => LlmError::NetworkError(format!("HTTP {}: {}", status, body)),
        }
    }
}

#[async_trait]
impl AsyncLlmProvider for AnthropicProvider {
    fn name(&self) -> &str {
        "anthropic"
    }

    fn models(&self) -> &[&str] {
        &[
            "claude-3-5-sonnet-20241022",
            "claude-3-opus-20240229",
            "claude-3-haiku-20240307",
        ]
    }

    fn model_info(&self, model: &str) -> Option<ModelInfo> {
        let context_window = match model {
            "claude-3-5-sonnet-20241022" => 200_000,
            "claude-3-opus-20240229" => 200_000,
            "claude-3-haiku-20240307" => 200_000,
            _ => return None,
        };

        Some(ModelInfo {
            id: model.to_string(),
            name: model.to_string(),
            provider: "anthropic".to_string(),
            context_window,
            supports_vision: true,
            supports_function_calling: true,
            supports_streaming: true,
        })
    }

    fn is_configured(&self) -> bool {
        !self.api_key.is_empty()
    }

    async fn complete(&self, request: &CompletionRequest) -> LlmResult<CompletionResponse> {
        debug!("Anthropic complete: model={}", request.model);

        let (system, messages) = self.convert_messages(&request.messages);

        let anthropic_request = AnthropicRequest {
            model: request.model.clone(),
            messages,
            system,
            max_tokens: request.max_tokens.unwrap_or(4096),
            temperature: request.temperature,
            top_p: request.top_p,
            stop_sequences: request.stop.clone(),
            stream: false,
        };

        let url = format!("{}/messages", self.base_url);
        let response = self
            .client
            .post(&url)
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", ANTHROPIC_VERSION)
            .header(header::CONTENT_TYPE, "application/json")
            .json(&anthropic_request)
            .send()
            .await
            .map_err(|e| LlmError::NetworkError(e.to_string()))?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(self.map_error(status, &body));
        }

        let anthropic_response: AnthropicResponse = response
            .json()
            .await
            .map_err(|e| LlmError::SerializationError(e.to_string()))?;

        Ok(self.convert_response(&request.model, anthropic_response))
    }

    fn complete_stream(&self, request: &CompletionRequest) -> BoxStream<'static, LlmResult<StreamChunk>> {
        debug!("Anthropic complete_stream: model={}", request.model);

        let (system, messages) = self.convert_messages(&request.messages);

        let anthropic_request = AnthropicRequest {
            model: request.model.clone(),
            messages,
            system,
            max_tokens: request.max_tokens.unwrap_or(4096),
            temperature: request.temperature,
            top_p: request.top_p,
            stop_sequences: request.stop.clone(),
            stream: true,
        };

        let url = format!("{}/messages", self.base_url);
        let client = self.client.clone();
        let api_key = self.api_key.clone();

        Box::pin(async_stream::stream! {
            let response = client
                .post(&url)
                .header("x-api-key", &api_key)
                .header("anthropic-version", ANTHROPIC_VERSION)
                .header(header::CONTENT_TYPE, "application/json")
                .json(&anthropic_request)
                .send()
                .await;

            let response = match response {
                Ok(r) => r,
                Err(e) => {
                    yield Err(LlmError::NetworkError(e.to_string()));
                    return;
                }
            };

            let status = response.status();
            if !status.is_success() {
                let body = response.text().await.unwrap_or_default();
                yield Err(LlmError::ProviderError {
                    provider: "anthropic".to_string(),
                    message: format!("HTTP {}: {}", status, body),
                });
                return;
            }

            // Stream the response
            let mut bytes_stream = response.bytes_stream();
            let mut buffer = String::new();
            let mut current_id = String::from("anthropic-stream");

            while let Some(chunk_result) = futures::StreamExt::next(&mut bytes_stream).await {
                let chunk_bytes = match chunk_result {
                    Ok(bytes) => bytes,
                    Err(e) => {
                        yield Err(LlmError::NetworkError(e.to_string()));
                        return;
                    }
                };

                buffer.push_str(&String::from_utf8_lossy(&chunk_bytes));

                // Process complete lines from buffer
                while let Some(newline_pos) = buffer.find('\n') {
                    let line = buffer[..newline_pos].trim().to_string();
                    buffer = buffer[newline_pos + 1..].to_string();

                    if line.is_empty() {
                        continue;
                    }

                    // Anthropic SSE format: "event: <type>" followed by "data: {...}"
                    if let Some(event_type) = line.strip_prefix("event: ") {
                        // Handle different event types
                        match event_type {
                            "message_start" | "content_block_start" | "ping" => {
                                // Skip these events, wait for data
                            }
                            "content_block_delta" => {
                                // Next line should have the data
                            }
                            "message_delta" | "content_block_stop" => {
                                // Skip these
                            }
                            "message_stop" => {
                                return;
                            }
                            _ => {
                                debug!("Unknown Anthropic event type: {}", event_type);
                            }
                        }
                    } else if let Some(data) = line.strip_prefix("data: ") {
                        // Parse the JSON data
                        match serde_json::from_str::<AnthropicStreamEvent>(data) {
                            Ok(event) => {
                                match event {
                                    AnthropicStreamEvent::MessageStart { message } => {
                                        current_id = message.id;
                                    }
                                    AnthropicStreamEvent::ContentBlockDelta { delta, .. } => {
                                        if let AnthropicDelta::TextDelta { text } = delta {
                                            yield Ok(StreamChunk {
                                                id: current_id.clone(),
                                                delta: StreamDelta {
                                                    content: Some(text),
                                                    tool_calls: None,
                                                },
                                                finish_reason: None,
                                            });
                                        }
                                    }
                                    AnthropicStreamEvent::MessageDelta { delta, .. } => {
                                        let finish_reason = match delta.stop_reason.as_deref() {
                                            Some("end_turn") => Some(FinishReason::Stop),
                                            Some("max_tokens") => Some(FinishReason::Length),
                                            Some("stop_sequence") => Some(FinishReason::Stop),
                                            _ => None,
                                        };
                                        if finish_reason.is_some() {
                                            yield Ok(StreamChunk {
                                                id: current_id.clone(),
                                                delta: StreamDelta {
                                                    content: None,
                                                    tool_calls: None,
                                                },
                                                finish_reason,
                                            });
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            Err(e) => {
                                debug!("Failed to parse Anthropic stream event: {} - data: {}", e, data);
                            }
                        }
                    }
                }
            }
        })
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

// Anthropic API types

#[derive(Debug, Serialize)]
struct AnthropicRequest {
    model: String,
    messages: Vec<AnthropicMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system: Option<String>,
    max_tokens: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top_p: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stop_sequences: Option<Vec<String>>,
    stream: bool,
}

#[derive(Debug, Serialize)]
struct AnthropicMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct AnthropicResponse {
    id: String,
    content: Vec<AnthropicContent>,
    stop_reason: Option<String>,
    usage: AnthropicUsage,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum AnthropicContent {
    Text { text: String },
}

#[derive(Debug, Deserialize)]
struct AnthropicUsage {
    input_tokens: u32,
    output_tokens: u32,
}

// Streaming types
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum AnthropicStreamEvent {
    MessageStart {
        message: AnthropicStreamMessage,
    },
    ContentBlockStart {
        index: u32,
    },
    ContentBlockDelta {
        index: u32,
        delta: AnthropicDelta,
    },
    ContentBlockStop {
        index: u32,
    },
    MessageDelta {
        delta: AnthropicMessageDelta,
    },
    MessageStop,
    Ping,
}

#[derive(Debug, Deserialize)]
struct AnthropicStreamMessage {
    id: String,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum AnthropicDelta {
    TextDelta { text: String },
}

#[derive(Debug, Deserialize)]
struct AnthropicMessageDelta {
    stop_reason: Option<String>,
}
