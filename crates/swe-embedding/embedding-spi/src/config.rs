//! Configuration-driven embedding provider setup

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
    pub fn from_env() -> Self {
        let mut config = Self::default();

        if let Ok(provider) = std::env::var("EMBEDDING_PROVIDER") {
            config.embedding.provider = provider.to_lowercase();
        }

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

        if let Some(ref env_var) = spec.base_url_env {
            if let Ok(url) = std::env::var(env_var) {
                if !url.is_empty() {
                    return Some(url);
                }
            }
        }

        spec.default_base_url.clone()
    }

    /// Resolve default model for the active provider
    pub fn resolve_default_model(&self) -> Option<String> {
        if let Some(ref model) = self.embedding.default_model {
            return Some(model.clone());
        }

        self.active_provider()?.default_model.clone()
    }

    /// Validate that the active provider is configured
    pub fn validate(&self) -> Result<(), ConfigError> {
        if !self.providers.has(&self.embedding.provider) {
            return Err(ConfigError::UnknownProvider {
                provider: self.embedding.provider.clone(),
                available: self
                    .providers
                    .list()
                    .iter()
                    .map(|s| s.to_string())
                    .collect(),
            });
        }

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
                write!(
                    f,
                    "Unknown provider '{}'. Available: {:?}",
                    provider, available
                )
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
    fn test_provider_ids() {
        assert_eq!(provider_id::OPENAI, "openai");
        assert_eq!(provider_id::VOYAGE, "voyage");
        assert_eq!(provider_id::COHERE, "cohere");
    }
}
