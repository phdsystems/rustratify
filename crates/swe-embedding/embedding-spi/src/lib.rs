//! Embedding SPI - Service Provider Interface for embedding backends
//!
//! This layer defines:
//! - Provider traits (EmbeddingProvider)
//! - Shared models (Embedding, EmbeddingResponse, EmbeddingUsage, etc.)
//! - Error types (EmbeddingError)
//! - Configuration types (EmbeddingProviderConfig, ProviderSpec, etc.)
//! - API key constants
//! - Provider macros for reducing boilerplate

pub mod config;
pub mod errors;
pub mod keys;
pub mod models;
pub mod traits;

pub use config::*;
pub use errors::*;
pub use keys::ALL_KEYS;
pub use models::*;
pub use traits::*;

// Re-export RetryableError trait from rustboot-error
pub use rustboot_error::RetryableError;

/// Generates a `map_error` function that converts HTTP status codes to `EmbeddingError`.
///
/// # Example
/// ```ignore
/// map_embedding_error!("openai");
///
/// // Generates:
/// fn map_error(status: reqwest::StatusCode, body: &str) -> EmbeddingError {
///     match status.as_u16() {
///         401 => EmbeddingError::AuthenticationFailed(body.to_string()),
///         429 => EmbeddingError::RateLimited { retry_after_ms: None },
///         _ => EmbeddingError::ProviderError {
///             provider: "openai".to_string(),
///             message: format!("{}: {}", status, body),
///         },
///     }
/// }
/// ```
#[macro_export]
macro_rules! map_embedding_error {
    ($provider_name:expr) => {
        fn map_error(status: reqwest::StatusCode, body: &str) -> $crate::EmbeddingError {
            match status.as_u16() {
                401 => $crate::EmbeddingError::AuthenticationFailed(body.to_string()),
                429 => $crate::EmbeddingError::RateLimited { retry_after_ms: None },
                _ => $crate::EmbeddingError::ProviderError {
                    provider: $provider_name.to_string(),
                    message: format!("{}: {}", status, body),
                },
            }
        }
    };
}

/// Generates a `from_env()` constructor that reads an API key from an environment variable.
///
/// # Example
/// ```ignore
/// embedding_from_env!("OPENAI_API_KEY");
///
/// // Generates:
/// pub fn from_env() -> EmbeddingResult<Self> {
///     let api_key = std::env::var("OPENAI_API_KEY").map_err(|_| {
///         EmbeddingError::AuthenticationFailed("OPENAI_API_KEY not set".to_string())
///     })?;
///     Ok(Self::new(api_key))
/// }
/// ```
#[macro_export]
macro_rules! embedding_from_env {
    ($env_var:expr) => {
        pub fn from_env() -> $crate::EmbeddingResult<Self> {
            let api_key = std::env::var($env_var).map_err(|_| {
                $crate::EmbeddingError::AuthenticationFailed(concat!($env_var, " not set").to_string())
            })?;
            Ok(Self::new(api_key))
        }
    };
}

/// Parses a JSON response, handling error status codes via `Self::map_error`.
///
/// Returns the deserialized response or an error.
///
/// # Example
/// ```ignore
/// let api_response: OpenAiResponse = embedding_json_response!(response);
/// ```
#[macro_export]
macro_rules! embedding_json_response {
    ($response:expr, $response_type:ty) => {{
        if !$response.status().is_success() {
            let status = $response.status();
            let body = $response.text().await.unwrap_or_default();
            return Err(Self::map_error(status, &body));
        }

        $response
            .json::<$response_type>()
            .await
            .map_err(|e| $crate::EmbeddingError::SerializationError(e.to_string()))?
    }};
}

/// Sends a POST request with Bearer auth and JSON payload.
///
/// # Example
/// ```ignore
/// let response = embedding_post_json!(self.client, OPENAI_API_URL, self.api_key, payload)?;
/// ```
#[macro_export]
macro_rules! embedding_post_json {
    ($client:expr, $url:expr, $api_key:expr, $payload:expr) => {{
        $client
            .post($url)
            .header("Authorization", format!("Bearer {}", $api_key))
            .header("Content-Type", "application/json")
            .json(&$payload)
            .send()
            .await
            .map_err(|e| $crate::EmbeddingError::NetworkError(e.to_string()))
    }};
}

/// Creates an `EmbeddingError::ProviderError` with the given provider name and message.
///
/// # Example
/// ```ignore
/// .ok_or_else(|| embedding_provider_error!("openai", "No embedding in response"))
/// ```
#[macro_export]
macro_rules! embedding_provider_error {
    ($provider:expr, $message:expr) => {
        $crate::EmbeddingError::ProviderError {
            provider: $provider.to_string(),
            message: $message.to_string(),
        }
    };
}

/// Generates standard trait method implementations for EmbeddingProvider.
///
/// This macro reduces 15-20 lines of boilerplate per provider to a single invocation.
///
/// # Generated Methods
/// - `fn name(&self) -> &str`
/// - `fn models(&self) -> &[&str]`
/// - `fn is_configured(&self) -> bool`
/// - `fn as_any(&self) -> &dyn Any`
///
/// # Usage
/// ```ignore
/// // Basic usage with api_key field
/// impl_embedding_provider_trait!(
///     for OpenAiEmbeddingProvider;
///     name: "openai",
///     models: OPENAI_MODELS
/// );
///
/// // With custom config field
/// impl_embedding_provider_trait!(
///     for CustomProvider;
///     name: "custom",
///     models: CUSTOM_MODELS,
///     config_field: token
/// );
/// ```
#[macro_export]
macro_rules! impl_embedding_provider_trait {
    // Full form with custom config field
    (for $provider_type:ty; name: $name:expr, models: $models:expr, config_field: $field:ident) => {
        impl $crate::EmbeddingProvider for $provider_type {
            fn name(&self) -> &str {
                $name
            }

            fn models(&self) -> &[&str] {
                $models
            }

            fn is_configured(&self) -> bool {
                !self.$field.is_empty()
            }

            fn as_any(&self) -> &dyn std::any::Any {
                self
            }
        }
    };

    // Default form (uses api_key as config field)
    (for $provider_type:ty; name: $name:expr, models: $models:expr) => {
        impl_embedding_provider_trait!(for $provider_type; name: $name, models: $models, config_field: api_key);
    };
}
