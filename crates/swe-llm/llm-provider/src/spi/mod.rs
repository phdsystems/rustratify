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

/// Generates `from_env()` and `new()` methods for LLM providers.
///
/// This macro reduces ~40 lines of boilerplate per provider to a single invocation.
///
/// # Usage
/// ```ignore
/// // Single API key env var:
/// llm_provider_init!("openai", "OPENAI_API_KEY", "OPENAI_BASE_URL", DEFAULT_BASE_URL);
///
/// // With fallback API key env var (for Gemini):
/// llm_provider_init!("gemini", "GOOGLE_API_KEY", "GEMINI_API_KEY", "GEMINI_BASE_URL", DEFAULT_BASE_URL);
/// ```
#[macro_export]
macro_rules! llm_provider_init {
    // Single API key variant
    ($provider_name:expr, $api_key_env:expr, $base_url_env:expr, $default_base_url:expr) => {
        /// Create provider from environment variables
        pub fn from_env() -> $crate::spi::LlmResult<Self> {
            let api_key = std::env::var($api_key_env).map_err(|_| {
                $crate::spi::LlmError::AuthenticationFailed(
                    concat!($api_key_env, " not set").to_string()
                )
            })?;

            let base_url = std::env::var($base_url_env)
                .unwrap_or_else(|_| $default_base_url.to_string());

            Ok(Self::new($crate::spi::ProviderConfig {
                name: $provider_name.to_string(),
                api_key: Some(api_key),
                base_url: Some(base_url),
                timeout_ms: 60_000,
                max_retries: 3,
                extra: Default::default(),
            }))
        }

        /// Create provider with explicit configuration
        pub fn new(config: $crate::spi::ProviderConfig) -> Self {
            let api_key = config.api_key.clone().unwrap_or_default();
            let base_url = config
                .base_url
                .clone()
                .unwrap_or_else(|| $default_base_url.to_string());

            let timeout = std::time::Duration::from_millis(config.timeout_ms);
            let client = reqwest::Client::builder()
                .timeout(timeout)
                .build()
                .expect("Failed to create HTTP client");

            Self {
                client,
                api_key,
                base_url,
            }
        }
    };

    // Fallback API key variant (primary, fallback)
    ($provider_name:expr, $api_key_env:expr, $fallback_env:expr, $base_url_env:expr, $default_base_url:expr) => {
        /// Create provider from environment variables
        pub fn from_env() -> $crate::spi::LlmResult<Self> {
            let api_key = std::env::var($api_key_env)
                .or_else(|_| std::env::var($fallback_env))
                .map_err(|_| {
                    $crate::spi::LlmError::AuthenticationFailed(
                        concat!($api_key_env, " or ", $fallback_env, " not set").to_string()
                    )
                })?;

            let base_url = std::env::var($base_url_env)
                .unwrap_or_else(|_| $default_base_url.to_string());

            Ok(Self::new($crate::spi::ProviderConfig {
                name: $provider_name.to_string(),
                api_key: Some(api_key),
                base_url: Some(base_url),
                timeout_ms: 60_000,
                max_retries: 3,
                extra: Default::default(),
            }))
        }

        /// Create provider with explicit configuration
        pub fn new(config: $crate::spi::ProviderConfig) -> Self {
            let api_key = config.api_key.clone().unwrap_or_default();
            let base_url = config
                .base_url
                .clone()
                .unwrap_or_else(|| $default_base_url.to_string());

            let timeout = std::time::Duration::from_millis(config.timeout_ms);
            let client = reqwest::Client::builder()
                .timeout(timeout)
                .build()
                .expect("Failed to create HTTP client");

            Self {
                client,
                api_key,
                base_url,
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

/// Generates provider registration match arms for service factory functions.
///
/// This macro generates match arms for different provider registration patterns,
/// reducing ~25 lines of boilerplate to 1 line per provider.
///
/// # Usage
/// ```ignore
/// // Config-driven registration (single API key)
/// register_provider_arm!(config, openai, OpenAiProvider, OPENAI_API_KEY);
///
/// // Config-driven with dual API keys (Gemini)
/// register_provider_arm!(config, gemini, GeminiProvider, GEMINI_API_KEY, GOOGLE_API_KEY);
///
/// // Secrets-driven registration
/// register_provider_arm!(secrets, openai, OpenAiProvider, OPENAI_API_KEY);
///
/// // All-providers mode (from_env)
/// register_provider_arm!(all, openai, OpenAiProvider);
/// ```
#[macro_export]
macro_rules! register_provider_arm {
    // Config-driven, single API key
    (config, $provider_id:expr, $ProviderType:ty, $api_key_const:ident) => {
        $provider_id => {
            if let Some(api_key) = config.resolve_api_key() {
                let mut provider_config = $crate::spi::ProviderConfig::default();
                provider_config.api_key = Some(api_key);
                if let Some(base_url) = config.resolve_base_url() {
                    provider_config.base_url = Some(base_url);
                }
                tracing::info!(concat!("Registered ", stringify!($provider_id), " provider (config-driven)"));
                service.register_provider(std::sync::Arc::new(<$ProviderType>::new(provider_config))).await;
            } else {
                return Err($crate::spi::LlmError::Configuration(format!(
                    concat!(stringify!($ProviderType), " API key not found. Set {} environment variable"),
                    $crate::spi::keys::$api_key_const
                )));
            }
        }
    };

    // Config-driven, dual API keys (Gemini)
    (config, $provider_id:expr, $ProviderType:ty, $api_key_const:ident, $alt_key_const:ident) => {
        $provider_id => {
            if let Some(api_key) = config.resolve_api_key() {
                let mut provider_config = $crate::spi::ProviderConfig::default();
                provider_config.api_key = Some(api_key);
                if let Some(base_url) = config.resolve_base_url() {
                    provider_config.base_url = Some(base_url);
                }
                tracing::info!(concat!("Registered ", stringify!($provider_id), " provider (config-driven)"));
                service.register_provider(std::sync::Arc::new(<$ProviderType>::new(provider_config))).await;
            } else {
                return Err($crate::spi::LlmError::Configuration(format!(
                    concat!(stringify!($ProviderType), " API key not found. Set {} or {} environment variable"),
                    $crate::spi::keys::$api_key_const,
                    $crate::spi::keys::$alt_key_const
                )));
            }
        }
    };

    // Secrets-driven, single API key
    (secrets, $provider_id:expr, $ProviderType:ty, $api_key_const:ident) => {
        $provider_id => {
            if let Some(key) = api_key {
                let mut provider_config = $crate::spi::ProviderConfig::default();
                provider_config.api_key = Some(key);
                if let Some(url) = base_url {
                    provider_config.base_url = Some(url);
                }
                tracing::info!(concat!("Registered ", stringify!($provider_id), " provider (secrets-driven)"));
                service.register_provider(std::sync::Arc::new(<$ProviderType>::new(provider_config))).await;
            } else {
                return Err($crate::spi::LlmError::Configuration(format!(
                    concat!(stringify!($ProviderType), " API key not found. Set {} in your secrets"),
                    $crate::spi::keys::$api_key_const
                )));
            }
        }
    };

    // Secrets-driven, dual API keys
    (secrets, $provider_id:expr, $ProviderType:ty, $api_key_const:ident, $alt_key_const:ident) => {
        $provider_id => {
            if let Some(key) = api_key {
                let mut provider_config = $crate::spi::ProviderConfig::default();
                provider_config.api_key = Some(key);
                if let Some(url) = base_url {
                    provider_config.base_url = Some(url);
                }
                tracing::info!(concat!("Registered ", stringify!($provider_id), " provider (secrets-driven)"));
                service.register_provider(std::sync::Arc::new(<$ProviderType>::new(provider_config))).await;
            } else {
                return Err($crate::spi::LlmError::Configuration(format!(
                    concat!(stringify!($ProviderType), " API key not found. Set {} or {} in your secrets"),
                    $crate::spi::keys::$api_key_const,
                    $crate::spi::keys::$alt_key_const
                )));
            }
        }
    };

    // All-providers mode
    (all, $provider_id:ident, $ProviderType:ty) => {
        if let Ok(provider) = <$ProviderType>::from_env() {
            tracing::info!(concat!("Registered ", stringify!($provider_id), " provider"));
            service.register_provider(std::sync::Arc::new(provider)).await;
        }
    };
}

/// Generates standard trait method implementations for AsyncLlmProvider.
///
/// This macro reduces 15-20 lines of boilerplate per provider to a single invocation.
/// Note: `model_info()`, `complete()`, and `complete_stream()` must still be
/// implemented manually as they are provider-specific.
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
/// impl_llm_provider_trait!(
///     for OpenAiProvider;
///     name: "openai",
///     models: &["gpt-4o", "gpt-4o-mini"]
/// );
///
/// // With custom config field
/// impl_llm_provider_trait!(
///     for CustomProvider;
///     name: "custom",
///     models: CUSTOM_MODELS,
///     config_field: token
/// );
/// ```
#[macro_export]
macro_rules! impl_llm_provider_trait {
    // Full form with custom config field (partial impl)
    (for $provider_type:ty; name: $name:expr, models: $models:expr, config_field: $field:ident) => {
        // Note: This generates a partial impl. The provider must still manually implement:
        // - model_info()
        // - complete()
        // - complete_stream()
        impl $provider_type {
            pub fn provider_name(&self) -> &str {
                $name
            }

            pub fn provider_models(&self) -> &[&str] {
                $models
            }

            pub fn provider_is_configured(&self) -> bool {
                !self.$field.is_empty()
            }

            pub fn provider_as_any(&self) -> &dyn std::any::Any {
                self
            }
        }
    };

    // Default form (uses api_key as config field)
    (for $provider_type:ty; name: $name:expr, models: $models:expr) => {
        impl_llm_provider_trait!(for $provider_type; name: $name, models: $models, config_field: api_key);
    };
}
