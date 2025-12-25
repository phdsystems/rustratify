//! Default implementation of the LlmService trait

use crate::api::{CompletionStream, LlmService};
use crate::spi::{CompletionRequest, CompletionResponse, LlmError, LlmResult, ModelInfo};
use crate::spi::AsyncLlmProvider;
use rustboot_error::RetryableError;
use rustboot_resilience::ExponentialBackoff;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

/// Default implementation of LlmService that routes requests to registered providers
#[derive(Debug)]
pub struct DefaultLlmService {
    /// Map of provider name to provider instance
    providers: RwLock<HashMap<String, Arc<dyn AsyncLlmProvider>>>,
    /// Map of model ID to provider name
    model_to_provider: RwLock<HashMap<String, String>>,
    /// Maximum number of retries for retryable errors
    max_retries: usize,
}

impl DefaultLlmService {
    /// Create a new DefaultLlmService with default retry settings
    pub fn new() -> Self {
        Self {
            providers: RwLock::new(HashMap::new()),
            model_to_provider: RwLock::new(HashMap::new()),
            max_retries: 3,
        }
    }

    /// Set the maximum number of retries for retryable errors
    pub fn with_max_retries(mut self, max_retries: usize) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// Register a provider and map its models
    ///
    /// # Arguments
    ///
    /// * `provider` - The provider to register
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let mut service = DefaultLlmService::new();
    /// service.register_provider(Arc::new(OpenAiProvider::from_env()?)).await;
    /// ```
    pub async fn register_provider(&self, provider: Arc<dyn AsyncLlmProvider>) {
        let provider_name = provider.name().to_string();
        debug!("Registering provider: {}", provider_name);

        // Map all provider models to this provider
        let mut model_map = self.model_to_provider.write().await;
        for model in provider.models() {
            debug!("  Mapping model {} -> {}", model, provider_name);
            model_map.insert(model.to_string(), provider_name.clone());
        }
        drop(model_map);

        // Store the provider
        let mut providers = self.providers.write().await;
        providers.insert(provider_name, provider);
    }

    /// Find the provider for a given model
    async fn find_provider(&self, model: &str) -> LlmResult<Arc<dyn AsyncLlmProvider>> {
        // First, try exact match in our model map
        let provider_name = {
            let model_map = self.model_to_provider.read().await;
            model_map.get(model).cloned()
        };

        if let Some(provider_name) = provider_name {
            let providers = self.providers.read().await;
            if let Some(provider) = providers.get(&provider_name) {
                return Ok(Arc::clone(provider));
            }
        }

        // Try prefix matching on all providers
        let providers = self.providers.read().await;
        for provider in providers.values() {
            if provider.supports(model) {
                return Ok(Arc::clone(provider));
            }
        }

        Err(LlmError::ModelNotFound(format!(
            "No provider found for model: {}",
            model
        )))
    }
}

impl Default for DefaultLlmService {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl LlmService for DefaultLlmService {
    async fn complete(&self, request: CompletionRequest) -> LlmResult<CompletionResponse> {
        debug!("Completing request for model: {}", request.model);
        let provider = self.find_provider(&request.model).await?;

        // Use rustboot-resilience for retry with retryability check
        let mut attempts = 0;
        let backoff = ExponentialBackoff::new(
            Duration::from_millis(100),
            Duration::from_secs(10),
            2.0,
        );

        loop {
            match provider.complete(&request).await {
                Ok(response) => return Ok(response),
                Err(error) => {
                    attempts += 1;

                    // Check if error is retryable using rustboot-error trait
                    if !error.is_retryable() {
                        debug!("Non-retryable error: {}", error);
                        return Err(error);
                    }

                    if attempts >= self.max_retries {
                        warn!("Max retries ({}) exceeded for model {}", self.max_retries, request.model);
                        return Err(error);
                    }

                    // Use error's retry_after_ms hint if available, else use backoff
                    let delay = error.retry_after_ms()
                        .map(Duration::from_millis)
                        .unwrap_or_else(|| backoff.next_delay(attempts));

                    info!(
                        "Retrying request (attempt {}/{}) after {:?}: {}",
                        attempts, self.max_retries, delay, error
                    );
                    tokio::time::sleep(delay).await;
                }
            }
        }
    }

    async fn complete_stream(&self, request: CompletionRequest) -> LlmResult<CompletionStream> {
        debug!("Streaming completion for model: {}", request.model);
        let provider = self.find_provider(&request.model).await?;
        Ok(provider.complete_stream(&request))
    }

    async fn list_models(&self) -> LlmResult<Vec<ModelInfo>> {
        debug!("Listing all models");
        let providers = self.providers.read().await;
        let mut models = Vec::new();

        for provider in providers.values() {
            for model_id in provider.models() {
                if let Some(info) = provider.model_info(model_id) {
                    models.push(info);
                } else {
                    // Create basic info if provider doesn't provide it
                    warn!(
                        "Provider {} doesn't provide info for model {}",
                        provider.name(),
                        model_id
                    );
                }
            }
        }

        Ok(models)
    }

    async fn model_info(&self, model: &str) -> LlmResult<ModelInfo> {
        debug!("Getting info for model: {}", model);
        let provider = self.find_provider(model).await?;
        provider
            .model_info(model)
            .ok_or_else(|| LlmError::ModelNotFound(format!("Model info not available: {}", model)))
    }

    fn is_model_available(&self, model: &str) -> bool {
        // Use blocking to check synchronously
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                self.find_provider(model).await.is_ok()
            })
        })
    }

    fn providers(&self) -> Vec<String> {
        // Use blocking to access async data synchronously
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                let providers = self.providers.read().await;
                providers.keys().cloned().collect()
            })
        })
    }
}
