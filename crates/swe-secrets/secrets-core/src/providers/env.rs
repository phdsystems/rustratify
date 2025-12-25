//! Environment variable secret provider

use secrets_common::{Secret, SecretKey, SecretSource, SecretValue, SecretsResult};
use secrets_spi::SecretProvider;
use std::collections::HashMap;

/// Secret provider that reads from environment variables
#[derive(Debug)]
pub struct EnvSecretProvider {
    /// Optional prefix for environment variables (e.g., "APP_")
    prefix: Option<String>,
    /// Custom mappings from SecretKey to environment variable name
    key_mapping: HashMap<String, String>,
}

impl EnvSecretProvider {
    /// Create a new environment variable provider with default settings
    pub fn new() -> Self {
        Self {
            prefix: None,
            key_mapping: HashMap::new(),
        }
    }

    /// Create a provider with a prefix for all environment variables
    ///
    /// Example: with prefix "APP_", key `OPENAI_API_KEY` looks up `APP_OPENAI_API_KEY`
    pub fn with_prefix(prefix: impl Into<String>) -> Self {
        Self {
            prefix: Some(prefix.into()),
            key_mapping: HashMap::new(),
        }
    }

    /// Create a provider with custom key mappings
    ///
    /// Maps logical key names to actual environment variable names.
    pub fn with_mapping(key_mapping: HashMap<String, String>) -> Self {
        Self {
            prefix: None,
            key_mapping,
        }
    }

    /// Add a custom mapping for a specific key
    pub fn map_key(mut self, key: impl Into<String>, env_var: impl Into<String>) -> Self {
        self.key_mapping.insert(key.into(), env_var.into());
        self
    }

    /// Get the environment variable name for a secret key
    pub fn env_var_name(&self, key: &SecretKey) -> String {
        let key_name = key.name();

        // Check custom mapping first
        if let Some(custom_name) = self.key_mapping.get(key_name) {
            return custom_name.clone();
        }

        // Use key name with optional prefix
        match &self.prefix {
            Some(prefix) => format!("{}{}", prefix, key_name),
            None => key_name.to_string(),
        }
    }
}

impl Default for EnvSecretProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl SecretProvider for EnvSecretProvider {
    fn name(&self) -> &str {
        "env"
    }

    fn is_configured(&self) -> bool {
        // Environment provider is always configured
        true
    }

    fn get(&self, key: &SecretKey) -> SecretsResult<Option<Secret>> {
        let env_var = self.env_var_name(key);

        match std::env::var(&env_var) {
            Ok(value) if !value.is_empty() => {
                tracing::debug!(provider = "env", key = %env_var, "Secret found");
                Ok(Some(Secret::new(
                    key.clone(),
                    SecretValue::new(value),
                    SecretSource::Environment,
                )))
            }
            Ok(_) => {
                tracing::debug!(provider = "env", key = %env_var, "Secret is empty");
                Ok(None)
            }
            Err(_) => {
                tracing::debug!(provider = "env", key = %env_var, "Secret not found");
                Ok(None)
            }
        }
    }

    fn has(&self, key: &SecretKey) -> bool {
        let env_var = self.env_var_name(key);
        std::env::var(&env_var)
            .map(|v| !v.is_empty())
            .unwrap_or(false)
    }

    fn priority(&self) -> u32 {
        // Environment variables have lowest priority (checked last)
        200
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_env_var_name_default() {
        let provider = EnvSecretProvider::new();
        assert_eq!(
            provider.env_var_name(&SecretKey::new("OPENAI_API_KEY")),
            "OPENAI_API_KEY"
        );
    }

    #[test]
    fn test_env_var_name_with_prefix() {
        let provider = EnvSecretProvider::with_prefix("APP_");
        assert_eq!(
            provider.env_var_name(&SecretKey::new("OPENAI_API_KEY")),
            "APP_OPENAI_API_KEY"
        );
    }

    #[test]
    fn test_env_var_name_with_mapping() {
        let mut mapping = HashMap::new();
        mapping.insert("OPENAI_API_KEY".to_string(), "CUSTOM_OPENAI_KEY".to_string());
        let provider = EnvSecretProvider::with_mapping(mapping);
        assert_eq!(
            provider.env_var_name(&SecretKey::new("OPENAI_API_KEY")),
            "CUSTOM_OPENAI_KEY"
        );
    }

    #[test]
    fn test_custom_key() {
        let provider = EnvSecretProvider::new();
        assert_eq!(
            provider.env_var_name(&SecretKey::new("MY_SECRET")),
            "MY_SECRET"
        );
    }
}
