//! LLM SPI - Service Provider Interface for LLM backends
//!
//! This module contains all the types, errors, traits, and configurations
//! needed for implementing and using LLM providers.
//!
//! ## Macros
//!
//! - [`map_llm_error!`] - Generate HTTP error mapping for LLM providers

pub mod config;
pub mod errors;
pub mod keys;
pub mod models;
pub mod provider_config;
pub mod traits;

// Re-export everything from submodules
pub use config::*;
pub use errors::*;
pub use models::*;
pub use provider_config::{AppLlmConfig, LlmConfig, ProviderSpec, ProvidersConfig};
pub use traits::*;

// Keys module is accessed as `llm_provider::spi::keys::OPENAI_API_KEY`
// rather than re-exported to keep namespace clean

/// Generates a `map_error` method that converts HTTP status codes to `LlmError`.
///
/// # Usage
/// ```ignore
/// // Default: uses 401 for authentication errors
/// map_llm_error!("openai");
///
/// // Custom: specify auth pattern for providers with different auth codes
/// map_llm_error!("gemini", auth: 401 | 403);
/// ```
///
/// # Generated Code
/// ```ignore
/// fn map_error(&self, status: reqwest::StatusCode, body: &str) -> LlmError {
///     match status.as_u16() {
///         401 => LlmError::AuthenticationFailed(body.to_string()),
///         429 => LlmError::RateLimited { retry_after_ms: None },
///         400 => LlmError::InvalidRequest(body.to_string()),
///         500..=599 => LlmError::ProviderError {
///             provider: "openai".to_string(),
///             message: body.to_string(),
///         },
///         _ => LlmError::NetworkError(format!("HTTP {}: {}", status, body)),
///     }
/// }
/// ```
#[macro_export]
macro_rules! map_llm_error {
    // Default: 401 for auth
    ($provider_name:expr) => {
        fn map_error(&self, status: reqwest::StatusCode, body: &str) -> $crate::spi::LlmError {
            match status.as_u16() {
                401 => $crate::spi::LlmError::AuthenticationFailed(body.to_string()),
                429 => $crate::spi::LlmError::RateLimited { retry_after_ms: None },
                400 => $crate::spi::LlmError::InvalidRequest(body.to_string()),
                500..=599 => $crate::spi::LlmError::ProviderError {
                    provider: $provider_name.to_string(),
                    message: body.to_string(),
                },
                _ => $crate::spi::LlmError::NetworkError(format!("HTTP {}: {}", status, body)),
            }
        }
    };
    // Custom auth pattern: for Gemini with 401 | 403
    ($provider_name:expr, auth: $($auth_code:pat_param)|+) => {
        fn map_error(&self, status: reqwest::StatusCode, body: &str) -> $crate::spi::LlmError {
            match status.as_u16() {
                $($auth_code)|+ => $crate::spi::LlmError::AuthenticationFailed(body.to_string()),
                429 => $crate::spi::LlmError::RateLimited { retry_after_ms: None },
                400 => $crate::spi::LlmError::InvalidRequest(body.to_string()),
                500..=599 => $crate::spi::LlmError::ProviderError {
                    provider: $provider_name.to_string(),
                    message: body.to_string(),
                },
                _ => $crate::spi::LlmError::NetworkError(format!("HTTP {}: {}", status, body)),
            }
        }
    };
}

/// Parses a JSON response, handling error status codes via `self.map_error`.
///
/// Returns the deserialized response or an error. Use within async provider methods.
///
/// # Example
/// ```ignore
/// let api_response = llm_json_response!(self, response, OpenAiResponse);
/// ```
#[macro_export]
macro_rules! llm_json_response {
    ($self:expr, $response:expr, $response_type:ty) => {{
        let status = $response.status();
        if !status.is_success() {
            let body = $response.text().await.unwrap_or_default();
            return Err($self.map_error(status, &body));
        }

        $response
            .json::<$response_type>()
            .await
            .map_err(|e| $crate::spi::LlmError::SerializationError(e.to_string()))?
    }};
}
