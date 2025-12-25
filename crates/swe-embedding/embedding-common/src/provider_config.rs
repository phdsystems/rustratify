//! Configuration-driven embedding provider setup
//!
//! This module enables provider selection via configuration rather than code.
//! Users specify which provider to use in config files, and the code remains
//! provider-agnostic.
//!
//! # Example Configuration (YAML)
//!
//! ```yaml
//! embedding:
//!   # Active provider - change this to switch providers without code changes
//!   provider: openai
//!
//!   # Default model to use (optional, provider has its own default)
//!   default_model: text-embedding-3-small
//!
//! # Provider-specific configurations
//! providers:
//!   openai:
//!     api_key_env: OPENAI_API_KEY
//!     base_url_env: OPENAI_BASE_URL
//!     default_base_url: https://api.openai.com/v1
//!   voyage:
//!     api_key_env: VOYAGE_API_KEY
//!     base_url_env: VOYAGE_BASE_URL
//!     default_base_url: https://api.voyageai.com/v1
//!   cohere:
//!     api_key_env: COHERE_API_KEY
//!     base_url_env: COHERE_BASE_URL
//!     default_base_url: https://api.cohere.ai/v1
//! ```
//!
//! # Usage
//!
//! ```rust,ignore
//! // Code is provider-agnostic - just load from config
//! let config = EmbeddingAppConfig::from_env();
//! let service = create_service_from_config(&config).await?;
//!
//! // Use the service without knowing which provider is active
//! let embedding = service.embed("Hello, world!").await?;
//! ```

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

/// Well-known provider identifiers
pub mod provider_id {
    pub const OPENAI: &str = "openai";
    pub const VOYAGE: &str = "voyage";
    pub const COHERE: &str = "cohere";
}

/// Main embedding configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingProviderConfig {
    /// Active provider identifier (e.g., "openai", "voyage", "cohere")
    pub provider: String,

    /// Default model to use (optional - provider has its own default)
    #[serde(default)]
    pub default_model: Option<String>,

    /// Request timeout in milliseconds
    #[serde(default = "default_timeout")]
    pub timeout_ms: u64,

    /// Maximum retries for failed requests
    #[serde(default = "default_max_retries")]
    pub max_retries: u32,
}

fn default_timeout() -> u64 {
    60_000
}

fn default_max_retries() -> u32 {
    3
}

impl Default for EmbeddingProviderConfig {
    fn default() -> Self {
        Self {
            provider: provider_id::OPENAI.to_string(),
            default_model: None,
            timeout_ms: default_timeout(),
            max_retries: default_max_retries(),
        }
    }
}

/// Configuration for a specific provider
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderSpec {
    /// Environment variable name for API key
    pub api_key_env: String,

    /// Environment variable for custom base URL
    #[serde(default)]
    pub base_url_env: Option<String>,

    /// Default base URL if not specified via environment
    #[serde(default)]
    pub default_base_url: Option<String>,

    /// Default model for this provider
    #[serde(default)]
    pub default_model: Option<String>,

    /// Additional provider-specific settings
    #[serde(default)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Registry of all provider configurations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvidersConfig {
    #[serde(flatten)]
    pub providers: HashMap<String, ProviderSpec>,
}

impl Default for ProvidersConfig {
    fn default() -> Self {
        let mut providers = HashMap::new();

        // OpenAI
        providers.insert(
            provider_id::OPENAI.to_string(),
            ProviderSpec {
                api_key_env: "OPENAI_API_KEY".to_string(),
                base_url_env: Some("OPENAI_BASE_URL".to_string()),
                default_base_url: Some("https://api.openai.com/v1".to_string()),
                default_model: Some("text-embedding-3-small".to_string()),
                extra: HashMap::new(),
            },
        );

        // Voyage
        providers.insert(
            provider_id::VOYAGE.to_string(),
            ProviderSpec {
                api_key_env: "VOYAGE_API_KEY".to_string(),
                base_url_env: Some("VOYAGE_BASE_URL".to_string()),
                default_base_url: Some("https://api.voyageai.com/v1".to_string()),
                default_model: Some("voyage-code-2".to_string()),
                extra: HashMap::new(),
            },
        );

        // Cohere
        providers.insert(
            provider_id::COHERE.to_string(),
            ProviderSpec {
                api_key_env: "COHERE_API_KEY".to_string(),
                base_url_env: Some("COHERE_BASE_URL".to_string()),
                default_base_url: Some("https://api.cohere.ai/v1".to_string()),
                default_model: Some("embed-english-v3.0".to_string()),
                extra: HashMap::new(),
            },
        );

        Self { providers }
    }
}

impl ProvidersConfig {
    /// Get configuration for a specific provider
    pub fn get(&self, provider_id: &str) -> Option<&ProviderSpec> {
        self.providers.get(provider_id)
    }

    /// Check if a provider is registered
    pub fn has(&self, provider_id: &str) -> bool {
        self.providers.contains_key(provider_id)
    }

    /// List all registered provider IDs
    pub fn list(&self) -> Vec<&str> {
        self.providers.keys().map(|s| s.as_str()).collect()
    }
}

/// Complete application configuration including embedding settings
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EmbeddingAppConfig {
    /// Embedding configuration
    #[serde(default)]
    pub embedding: EmbeddingProviderConfig,

    /// Provider specifications
    #[serde(default)]
    pub providers: ProvidersConfig,
}

impl EmbeddingAppConfig {
    /// Load configuration from a YAML file
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        let content = std::fs::read_to_string(path.as_ref()).map_err(|e| ConfigError::Io {
            path: path.as_ref().to_string_lossy().to_string(),
            source: e,
        })?;

        Self::from_yaml(&content)
    }

    /// Parse configuration from YAML string
    pub fn from_yaml(yaml: &str) -> Result<Self, ConfigError> {
        serde_yaml::from_str(yaml).map_err(ConfigError::Parse)
    }

    /// Load from environment with defaults
    ///
    /// Checks `EMBEDDING_PROVIDER` environment variable to set active provider.
    pub fn from_env() -> Self {
        let mut config = Self::default();

        // Allow overriding provider via environment
        if let Ok(provider) = std::env::var("EMBEDDING_PROVIDER") {
            config.embedding.provider = provider.to_lowercase();
        }

        // Allow overriding default model via environment
        if let Ok(model) = std::env::var("EMBEDDING_DEFAULT_MODEL") {
            config.embedding.default_model = Some(model);
        }

        config
    }

    /// Get the active provider specification
    pub fn active_provider(&self) -> Option<&ProviderSpec> {
        self.providers.get(&self.embedding.provider)
    }

    /// Resolve API key for the active provider from environment
    pub fn resolve_api_key(&self) -> Option<String> {
        let spec = self.active_provider()?;

        if let Ok(key) = std::env::var(&spec.api_key_env) {
            if !key.is_empty() {
                return Some(key);
            }
        }

        None
    }

    /// Resolve base URL for the active provider
    pub fn resolve_base_url(&self) -> Option<String> {
        let spec = self.active_provider()?;

        // Try env var first
        if let Some(ref env_var) = spec.base_url_env {
            if let Ok(url) = std::env::var(env_var) {
                if !url.is_empty() {
                    return Some(url);
                }
            }
        }

        // Fall back to default
        spec.default_base_url.clone()
    }

    /// Resolve default model for the active provider
    pub fn resolve_default_model(&self) -> Option<String> {
        // Config-level default takes precedence
        if let Some(ref model) = self.embedding.default_model {
            return Some(model.clone());
        }

        // Fall back to provider default
        self.active_provider()?.default_model.clone()
    }

    /// Validate that the active provider is configured
    pub fn validate(&self) -> Result<(), ConfigError> {
        // Check provider exists
        if !self.providers.has(&self.embedding.provider) {
            return Err(ConfigError::UnknownProvider {
                provider: self.embedding.provider.clone(),
                available: self.providers.list().iter().map(|s| s.to_string()).collect(),
            });
        }

        // Check API key is available
        if self.resolve_api_key().is_none() {
            let spec = self.active_provider().unwrap();
            return Err(ConfigError::MissingApiKey {
                provider: self.embedding.provider.clone(),
                env_var: spec.api_key_env.clone(),
            });
        }

        Ok(())
    }
}

/// Configuration errors
#[derive(Debug)]
pub enum ConfigError {
    Io {
        path: String,
        source: std::io::Error,
    },
    Parse(serde_yaml::Error),
    UnknownProvider {
        provider: String,
        available: Vec<String>,
    },
    MissingApiKey {
        provider: String,
        env_var: String,
    },
    /// Error from secrets service
    Secrets(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::Io { path, source } => {
                write!(f, "Failed to read config file '{}': {}", path, source)
            }
            ConfigError::Parse(e) => {
                write!(f, "Failed to parse config: {}", e)
            }
            ConfigError::UnknownProvider { provider, available } => {
                write!(f, "Unknown provider '{}'. Available: {:?}", provider, available)
            }
            ConfigError::MissingApiKey { provider, env_var } => {
                write!(
                    f,
                    "Missing API key for provider '{}'. Set {} environment variable",
                    provider, env_var
                )
            }
            ConfigError::Secrets(msg) => {
                write!(f, "Secrets error: {}", msg)
            }
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConfigError::Io { source, .. } => Some(source),
            ConfigError::Parse(e) => Some(e),
            _ => None,
        }
    }
}

impl From<serde_yaml::Error> for ConfigError {
    fn from(e: serde_yaml::Error) -> Self {
        ConfigError::Parse(e)
    }
}

// =============================================================================
// Secrets Integration (feature: secrets)
// =============================================================================

#[cfg(feature = "secrets")]
mod secrets_integration {
    use super::*;
    use swe_secrets::{SecretService, SecretsError};

    impl EmbeddingAppConfig {
        /// Resolve API key using the secrets service
        ///
        /// # Example
        ///
        /// ```rust,ignore
        /// use swe_embedding::{EmbeddingAppConfig, create_service_with_secrets};
        /// use swe_secrets::from_env;
        ///
        /// let config = EmbeddingAppConfig::from_env();
        /// let secrets = from_env().await?;
        /// let api_key = config.resolve_api_key_with_secrets(&secrets).await?;
        /// ```
        pub async fn resolve_api_key_with_secrets<S: SecretService>(
            &self,
            secrets: &S,
        ) -> Result<Option<String>, SecretsError> {
            let spec = match self.active_provider() {
                Some(s) => s,
                None => return Ok(None),
            };

            // Try to get the API key from secrets
            if let Some(secret) = secrets.get_opt(&spec.api_key_env).await? {
                let value = secret.value.expose().to_string();
                if !value.is_empty() {
                    return Ok(Some(value));
                }
            }

            Ok(None)
        }

        /// Resolve base URL using the secrets service
        ///
        /// Tries the configured base URL environment variable first,
        /// then falls back to the default URL.
        pub async fn resolve_base_url_with_secrets<S: SecretService>(
            &self,
            secrets: &S,
        ) -> Result<Option<String>, SecretsError> {
            let spec = match self.active_provider() {
                Some(s) => s,
                None => return Ok(None),
            };

            // Try env var first
            if let Some(ref env_var) = spec.base_url_env {
                if let Some(secret) = secrets.get_opt(env_var).await? {
                    let value = secret.value.expose().to_string();
                    if !value.is_empty() {
                        return Ok(Some(value));
                    }
                }
            }

            // Fall back to default
            Ok(spec.default_base_url.clone())
        }

        /// Validate configuration using the secrets service
        ///
        /// Checks that the provider is known and has an API key available.
        pub async fn validate_with_secrets<S: SecretService>(
            &self,
            secrets: &S,
        ) -> Result<(), ConfigError> {
            // Check provider exists
            if !self.providers.has(&self.embedding.provider) {
                return Err(ConfigError::UnknownProvider {
                    provider: self.embedding.provider.clone(),
                    available: self.providers.list().iter().map(|s| s.to_string()).collect(),
                });
            }

            // Check API key is available
            let api_key = self
                .resolve_api_key_with_secrets(secrets)
                .await
                .map_err(|e| ConfigError::Secrets(e.to_string()))?;

            if api_key.is_none() {
                let spec = self.active_provider().unwrap();
                return Err(ConfigError::MissingApiKey {
                    provider: self.embedding.provider.clone(),
                    env_var: spec.api_key_env.clone(),
                });
            }

            Ok(())
        }
    }
}

// Re-export secrets types when feature is enabled
#[cfg(feature = "secrets")]
pub use swe_secrets::{SecretService, SecretsError};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = EmbeddingAppConfig::default();
        assert_eq!(config.embedding.provider, "openai");
        assert!(config.providers.has("openai"));
        assert!(config.providers.has("voyage"));
        assert!(config.providers.has("cohere"));
    }

    #[test]
    fn test_parse_yaml() {
        let yaml = r#"
embedding:
  provider: voyage
  default_model: voyage-code-2

providers:
  voyage:
    api_key_env: VOYAGE_API_KEY
    default_base_url: https://api.voyageai.com/v1
"#;

        let config = EmbeddingAppConfig::from_yaml(yaml).unwrap();
        assert_eq!(config.embedding.provider, "voyage");
        assert_eq!(
            config.embedding.default_model,
            Some("voyage-code-2".to_string())
        );
    }

    #[test]
    fn test_provider_list() {
        let config = ProvidersConfig::default();
        let providers = config.list();
        assert!(providers.contains(&"openai"));
        assert!(providers.contains(&"voyage"));
        assert!(providers.contains(&"cohere"));
    }

    #[test]
    fn test_unknown_provider_error() {
        let mut config = EmbeddingAppConfig::default();
        config.embedding.provider = "unknown-provider".to_string();

        let result = config.validate();
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            ConfigError::UnknownProvider { .. }
        ));
    }

    #[test]
    fn test_from_env_default_provider() {
        std::env::remove_var("EMBEDDING_PROVIDER");

        let config = EmbeddingAppConfig::from_env();
        assert_eq!(config.embedding.provider, "openai"); // Default
    }

    #[test]
    fn test_from_env_custom_provider() {
        // Clean up first to ensure isolation from other tests
        std::env::remove_var("EMBEDDING_PROVIDER");
        std::env::set_var("EMBEDDING_PROVIDER", "VOYAGE");

        let config = EmbeddingAppConfig::from_env();
        assert_eq!(config.embedding.provider, "voyage"); // Lowercased

        std::env::remove_var("EMBEDDING_PROVIDER");
    }

    #[test]
    fn test_from_env_custom_model() {
        std::env::set_var("EMBEDDING_DEFAULT_MODEL", "text-embedding-3-large");

        let config = EmbeddingAppConfig::from_env();
        assert_eq!(
            config.embedding.default_model,
            Some("text-embedding-3-large".to_string())
        );

        std::env::remove_var("EMBEDDING_DEFAULT_MODEL");
    }

    #[test]
    fn test_resolve_api_key() {
        std::env::set_var("TEST_EMBED_API_KEY", "sk-test-embed-123");

        let mut config = EmbeddingAppConfig::default();
        config.embedding.provider = "test-provider".to_string();
        config.providers.providers.insert(
            "test-provider".to_string(),
            ProviderSpec {
                api_key_env: "TEST_EMBED_API_KEY".to_string(),
                base_url_env: None,
                default_base_url: None,
                default_model: None,
                extra: HashMap::new(),
            },
        );

        let key = config.resolve_api_key();
        assert_eq!(key, Some("sk-test-embed-123".to_string()));

        std::env::remove_var("TEST_EMBED_API_KEY");
    }

    #[test]
    fn test_resolve_base_url_from_env() {
        std::env::set_var("CUSTOM_EMBED_URL", "https://custom.embed.api.com");

        let mut config = EmbeddingAppConfig::default();
        config.embedding.provider = "test-provider".to_string();
        config.providers.providers.insert(
            "test-provider".to_string(),
            ProviderSpec {
                api_key_env: "API_KEY".to_string(),
                base_url_env: Some("CUSTOM_EMBED_URL".to_string()),
                default_base_url: Some("https://default.embed.api.com".to_string()),
                default_model: None,
                extra: HashMap::new(),
            },
        );

        let url = config.resolve_base_url();
        assert_eq!(url, Some("https://custom.embed.api.com".to_string())); // Env takes precedence

        std::env::remove_var("CUSTOM_EMBED_URL");
    }

    #[test]
    fn test_active_provider() {
        let config = EmbeddingAppConfig::default();
        let provider = config.active_provider();
        assert!(provider.is_some());
        assert_eq!(provider.unwrap().api_key_env, "OPENAI_API_KEY");
    }

    #[test]
    fn test_provider_ids() {
        assert_eq!(provider_id::OPENAI, "openai");
        assert_eq!(provider_id::VOYAGE, "voyage");
        assert_eq!(provider_id::COHERE, "cohere");
    }

    #[test]
    fn test_resolve_default_model() {
        let config = EmbeddingAppConfig::default();
        let model = config.resolve_default_model();
        assert_eq!(model, Some("text-embedding-3-small".to_string())); // OpenAI default
    }
}
