//! SWE-Embedding - Unified embedding generation (SEA Pattern Facade)
//!
//! # Architecture
//!
//! - **embedding-common**: Types and errors
//! - **embedding-spi**: Provider trait
//! - **embedding-api**: Service trait
//! - **embedding-core**: Provider implementations
//! - **swe-embedding** (this): Facade
//!
//! # Configuration-Driven Design
//!
//! Provider selection is driven by configuration, not code. Set the active
//! provider via environment variable or config file:
//!
//! ```bash
//! # Select provider via environment
//! export EMBEDDING_PROVIDER=openai
//! export EMBEDDING_DEFAULT_MODEL=text-embedding-3-large
//! ```
//!
//! Or via YAML configuration:
//!
//! ```yaml
//! embedding:
//!   provider: voyage
//!   default_model: voyage-code-2
//! ```
//!
//! # Quick Start
//!
//! ```rust,ignore
//! use swe_embedding::{create_service, EmbeddingService};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // Create service - provider determined by EMBEDDING_PROVIDER env var
//!     let service = create_service()?;
//!     let embedding = service.embed("Hello, world!").await?;
//!     println!("Dimension: {}", embedding.len());
//!     Ok(())
//! }
//! ```

// Re-export common types
pub use embedding_common::*;

// Re-export keys module for API key constants
pub use embedding_common::keys;

// Re-export provider config types
pub use embedding_common::provider_config::{self, provider_id, EmbeddingAppConfig};

// Re-export API traits
pub use embedding_api::EmbeddingService;

// Re-export SPI for implementors
pub use embedding_spi::EmbeddingProvider;

// Re-export core
pub use embedding_core::DefaultEmbeddingService;

#[cfg(feature = "openai")]
pub use embedding_core::OpenAiEmbeddingProvider;

#[cfg(feature = "voyage")]
pub use embedding_core::VoyageEmbeddingProvider;

#[cfg(feature = "cohere")]
pub use embedding_core::CohereEmbeddingProvider;

/// Create embedding service with provider selected from configuration
///
/// The active provider is determined by the `EMBEDDING_PROVIDER` environment variable.
/// If not set, defaults to "openai". The code remains provider-agnostic.
///
/// Supported providers:
/// - `openai` - Uses `OPENAI_API_KEY`
/// - `voyage` - Uses `VOYAGE_API_KEY`
/// - `cohere` - Uses `COHERE_API_KEY`
///
/// # Example
/// ```no_run
/// # fn example() -> Result<(), Box<dyn std::error::Error>> {
/// // Set EMBEDDING_PROVIDER=voyage to use Voyage without code changes
/// let service = swe_embedding::create_service()?;
/// # Ok(())
/// # }
/// ```
pub fn create_service() -> EmbeddingResult<Box<dyn EmbeddingService>> {
    let config = EmbeddingAppConfig::from_env();
    create_service_from_config(&config)
}

/// Create a service from explicit configuration
///
/// Use this for programmatic configuration or when loading from a config file.
///
/// # Example
/// ```no_run
/// use swe_embedding::{create_service_from_config, EmbeddingAppConfig};
///
/// # fn example() -> Result<(), Box<dyn std::error::Error>> {
/// let config = EmbeddingAppConfig::load("config.yml")?;
/// let service = create_service_from_config(&config)?;
/// # Ok(())
/// # }
/// ```
pub fn create_service_from_config(config: &EmbeddingAppConfig) -> EmbeddingResult<Box<dyn EmbeddingService>> {
    let provider_name = &config.embedding.provider;

    tracing::debug!("Creating embedding service with provider: {}", provider_name);

    match provider_name.as_str() {
        #[cfg(feature = "openai")]
        provider_id::OPENAI => {
            if let Some(api_key) = config.resolve_api_key() {
                let mut provider = OpenAiEmbeddingProvider::new(api_key);
                if let Some(model) = config.resolve_default_model() {
                    provider = OpenAiEmbeddingProvider::from_env_with_model(&model)
                        .unwrap_or(provider);
                }
                tracing::info!("Registered OpenAI embedding provider (config-driven)");
                Ok(Box::new(DefaultEmbeddingService::new(provider)))
            } else {
                Err(EmbeddingError::Configuration(format!(
                    "OpenAI API key not found. Set {} environment variable",
                    keys::OPENAI_API_KEY
                )))
            }
        }

        #[cfg(feature = "voyage")]
        provider_id::VOYAGE => {
            if let Some(api_key) = config.resolve_api_key() {
                let provider = VoyageEmbeddingProvider::new(api_key);
                tracing::info!("Registered Voyage embedding provider (config-driven)");
                Ok(Box::new(DefaultEmbeddingService::new(provider)))
            } else {
                Err(EmbeddingError::Configuration(format!(
                    "Voyage API key not found. Set {} environment variable",
                    keys::VOYAGE_API_KEY
                )))
            }
        }

        #[cfg(feature = "cohere")]
        provider_id::COHERE => {
            if let Some(api_key) = config.resolve_api_key() {
                let provider = CohereEmbeddingProvider::new(api_key);
                tracing::info!("Registered Cohere embedding provider (config-driven)");
                Ok(Box::new(DefaultEmbeddingService::new(provider)))
            } else {
                Err(EmbeddingError::Configuration(format!(
                    "Cohere API key not found. Set {} environment variable",
                    keys::COHERE_API_KEY
                )))
            }
        }

        other => {
            Err(EmbeddingError::Configuration(format!(
                "Unknown provider '{}'. Supported: openai, voyage, cohere",
                other
            )))
        }
    }
}

// Legacy provider-specific factory functions (kept for backward compatibility)

/// Create OpenAI embedding service from environment (legacy)
///
/// Prefer using `create_service()` with `EMBEDDING_PROVIDER=openai` for config-driven approach.
#[cfg(feature = "openai")]
pub fn create_openai_service() -> EmbeddingResult<DefaultEmbeddingService<OpenAiEmbeddingProvider>> {
    let provider = OpenAiEmbeddingProvider::from_env()?;
    Ok(DefaultEmbeddingService::new(provider))
}

/// Create OpenAI embedding service with specific model (legacy)
///
/// Prefer using `create_service()` with `EMBEDDING_DEFAULT_MODEL` for config-driven approach.
#[cfg(feature = "openai")]
pub fn create_openai_service_with_model(model: &str) -> EmbeddingResult<DefaultEmbeddingService<OpenAiEmbeddingProvider>> {
    let provider = OpenAiEmbeddingProvider::from_env_with_model(model)?;
    Ok(DefaultEmbeddingService::new(provider))
}

/// Create Voyage embedding service from environment (legacy)
///
/// Prefer using `create_service()` with `EMBEDDING_PROVIDER=voyage` for config-driven approach.
#[cfg(feature = "voyage")]
pub fn create_voyage_service() -> EmbeddingResult<DefaultEmbeddingService<VoyageEmbeddingProvider>> {
    let provider = VoyageEmbeddingProvider::from_env()?;
    Ok(DefaultEmbeddingService::new(provider))
}

/// Create Cohere embedding service from environment (legacy)
///
/// Prefer using `create_service()` with `EMBEDDING_PROVIDER=cohere` for config-driven approach.
#[cfg(feature = "cohere")]
pub fn create_cohere_service() -> EmbeddingResult<DefaultEmbeddingService<CohereEmbeddingProvider>> {
    let provider = CohereEmbeddingProvider::from_env()?;
    Ok(DefaultEmbeddingService::new(provider))
}

/// Calculate cosine similarity between two embedding vectors
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    if norm_a == 0.0 || norm_b == 0.0 {
        0.0
    } else {
        dot / (norm_a * norm_b)
    }
}

/// Calculate euclidean distance between two embedding vectors
pub fn euclidean_distance(a: &[f32], b: &[f32]) -> f32 {
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| (x - y).powi(2))
        .sum::<f32>()
        .sqrt()
}

// =============================================================================
// Secrets Integration (feature: secrets)
// =============================================================================

#[cfg(feature = "secrets")]
mod secrets_integration {
    use super::*;
    use swe_secrets::SecretService;

    /// Create embedding service using the secrets service for API key retrieval
    ///
    /// This is the recommended way to create a service when using swe-secrets
    /// for centralized secret management.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use swe_embedding::create_service_with_secrets;
    /// use swe_secrets::from_env;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let secrets = from_env().await?;
    ///     let service = create_service_with_secrets(&secrets).await?;
    ///     Ok(())
    /// }
    /// ```
    pub async fn create_service_with_secrets<S: SecretService>(
        secrets: &S,
    ) -> EmbeddingResult<Box<dyn EmbeddingService>> {
        let config = EmbeddingAppConfig::from_env();
        create_service_from_config_with_secrets(&config, secrets).await
    }

    /// Create embedding service from config using the secrets service
    ///
    /// Combines explicit configuration with secrets-based API key retrieval.
    pub async fn create_service_from_config_with_secrets<S: SecretService>(
        config: &EmbeddingAppConfig,
        secrets: &S,
    ) -> EmbeddingResult<Box<dyn EmbeddingService>> {
        let provider_name = &config.embedding.provider;

        tracing::debug!(
            "Creating embedding service with provider: {} (using secrets)",
            provider_name
        );

        // Resolve API key using secrets service
        let api_key = config
            .resolve_api_key_with_secrets(secrets)
            .await
            .map_err(|e| EmbeddingError::Configuration(format!("Secrets error: {}", e)))?;

        match provider_name.as_str() {
            #[cfg(feature = "openai")]
            provider_id::OPENAI => {
                if let Some(key) = api_key {
                    let mut provider = OpenAiEmbeddingProvider::new(key);
                    if let Some(model) = config.resolve_default_model() {
                        provider = OpenAiEmbeddingProvider::from_env_with_model(&model)
                            .unwrap_or(provider);
                    }
                    tracing::info!("Registered OpenAI embedding provider (secrets-driven)");
                    Ok(Box::new(DefaultEmbeddingService::new(provider)))
                } else {
                    Err(EmbeddingError::Configuration(format!(
                        "OpenAI API key not found. Set {} in your secrets",
                        keys::OPENAI_API_KEY
                    )))
                }
            }

            #[cfg(feature = "voyage")]
            provider_id::VOYAGE => {
                if let Some(key) = api_key {
                    let provider = VoyageEmbeddingProvider::new(key);
                    tracing::info!("Registered Voyage embedding provider (secrets-driven)");
                    Ok(Box::new(DefaultEmbeddingService::new(provider)))
                } else {
                    Err(EmbeddingError::Configuration(format!(
                        "Voyage API key not found. Set {} in your secrets",
                        keys::VOYAGE_API_KEY
                    )))
                }
            }

            #[cfg(feature = "cohere")]
            provider_id::COHERE => {
                if let Some(key) = api_key {
                    let provider = CohereEmbeddingProvider::new(key);
                    tracing::info!("Registered Cohere embedding provider (secrets-driven)");
                    Ok(Box::new(DefaultEmbeddingService::new(provider)))
                } else {
                    Err(EmbeddingError::Configuration(format!(
                        "Cohere API key not found. Set {} in your secrets",
                        keys::COHERE_API_KEY
                    )))
                }
            }

            other => Err(EmbeddingError::Configuration(format!(
                "Unknown provider '{}'. Supported: openai, voyage, cohere",
                other
            ))),
        }
    }
}

#[cfg(feature = "secrets")]
pub use secrets_integration::{
    create_service_from_config_with_secrets, create_service_with_secrets,
};

#[cfg(feature = "secrets")]
pub use swe_secrets::{SecretService, SecretsError};
