//! Default secret service implementation

use async_trait::async_trait;
use secrets_api::SecretService;
use secrets_common::{
    Secret, SecretKey, SecretValue, SecretWriteResult, SecretsConfig, SecretsError, SecretsResult,
};
use secrets_spi::SecretProvider;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Default implementation of the secret service
#[derive(Debug)]
pub struct DefaultSecretService {
    /// Registered providers, sorted by priority
    providers: RwLock<Vec<Arc<dyn SecretProvider>>>,
    /// Configuration
    config: SecretsConfig,
}

impl DefaultSecretService {
    /// Create a new secret service with default configuration
    pub fn new() -> Self {
        Self {
            providers: RwLock::new(Vec::new()),
            config: SecretsConfig::default(),
        }
    }

    /// Create a new secret service with custom configuration
    pub fn with_config(config: SecretsConfig) -> Self {
        Self {
            providers: RwLock::new(Vec::new()),
            config,
        }
    }

    /// Add a provider to the service
    ///
    /// Providers are automatically sorted by priority.
    pub async fn add_provider(&self, provider: Arc<dyn SecretProvider>) {
        let mut providers = self.providers.write().await;
        providers.push(provider);
        providers.sort_by_key(|p| p.priority());
        tracing::debug!(
            providers = ?providers.iter().map(|p| p.name()).collect::<Vec<_>>(),
            "Providers updated"
        );
    }

    /// Remove a provider by name
    pub async fn remove_provider(&self, name: &str) {
        let mut providers = self.providers.write().await;
        providers.retain(|p| p.name() != name);
    }

    /// Get the configuration
    pub fn config(&self) -> &SecretsConfig {
        &self.config
    }

    /// Internal implementation for get operations
    async fn get_impl(&self, key: &SecretKey) -> SecretsResult<Option<Secret>> {
        let providers = self.providers.read().await;

        for provider in providers.iter() {
            if !provider.is_configured() {
                tracing::debug!(
                    provider = provider.name(),
                    "Skipping unconfigured provider"
                );
                continue;
            }

            match provider.get(key) {
                Ok(Some(secret)) => {
                    tracing::debug!(
                        provider = provider.name(),
                        key = %key,
                        "Secret found"
                    );
                    return Ok(Some(secret));
                }
                Ok(None) => {
                    // Try next provider
                    continue;
                }
                Err(e) => {
                    tracing::warn!(
                        provider = provider.name(),
                        key = %key,
                        error = %e,
                        "Error fetching secret, trying next provider"
                    );
                    // Try next provider on error
                    continue;
                }
            }
        }

        tracing::debug!(key = %key, "Secret not found in any provider");
        Ok(None)
    }

    /// Internal implementation for has operations
    async fn has_impl(&self, key: &SecretKey) -> bool {
        let providers = self.providers.read().await;

        for provider in providers.iter() {
            if provider.is_configured() && provider.has(key) {
                return true;
            }
        }

        false
    }
}

impl Default for DefaultSecretService {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SecretService for DefaultSecretService {
    async fn get(&self, key: impl Into<SecretKey> + Send) -> SecretsResult<Secret> {
        let key = key.into();
        self.get_impl(&key).await?.ok_or_else(|| {
            SecretsError::NotFound(format!("Secret '{}' not found in any provider", key))
        })
    }

    async fn get_opt(&self, key: impl Into<SecretKey> + Send) -> SecretsResult<Option<Secret>> {
        let key = key.into();
        self.get_impl(&key).await
    }

    async fn has(&self, key: impl Into<SecretKey> + Send) -> bool {
        let key = key.into();
        self.has_impl(&key).await
    }

    async fn get_many(&self, keys: &[SecretKey]) -> SecretsResult<HashMap<SecretKey, Secret>> {
        let mut result = HashMap::new();

        for key in keys {
            if let Some(secret) = self.get_impl(key).await? {
                result.insert(key.clone(), secret);
            }
        }

        Ok(result)
    }

    async fn validate(&self, required: &[SecretKey]) -> SecretsResult<()> {
        let mut missing = Vec::new();

        for key in required {
            if !self.has_impl(key).await {
                missing.push(key.to_string());
            }
        }

        if missing.is_empty() {
            Ok(())
        } else {
            Err(SecretsError::NotFound(format!(
                "Missing required secrets: {}",
                missing.join(", ")
            )))
        }
    }

    async fn refresh(&self) -> SecretsResult<()> {
        let providers = self.providers.read().await;

        for provider in providers.iter() {
            if let Err(e) = provider.refresh() {
                tracing::warn!(
                    provider = provider.name(),
                    error = %e,
                    "Failed to refresh provider"
                );
            }
        }

        Ok(())
    }

    fn providers(&self) -> Vec<&str> {
        // Note: This is a sync method, so we can't await.
        // In practice, this should be called after setup is complete.
        // For now, return empty - callers should use async methods.
        vec![]
    }

    fn supports_write(&self) -> bool {
        // Note: This is a sync method, can't await properly.
        // This is a best-effort check.
        false
    }

    async fn create(
        &self,
        key: impl Into<SecretKey> + Send,
        value: impl Into<SecretValue> + Send,
    ) -> SecretsResult<SecretWriteResult> {
        let key = key.into();
        let value = value.into();
        let providers = self.providers.read().await;

        // Find the first writable provider
        for provider in providers.iter() {
            if provider.supports_write() {
                return provider.create(&key, &value);
            }
        }

        Err(SecretsError::NoWritableProviders)
    }

    async fn update(
        &self,
        key: impl Into<SecretKey> + Send,
        value: impl Into<SecretValue> + Send,
    ) -> SecretsResult<SecretWriteResult> {
        let key = key.into();
        let value = value.into();
        let providers = self.providers.read().await;

        // Find the provider that has this key and supports writes
        for provider in providers.iter() {
            if provider.has(&key) && provider.supports_write() {
                return provider.update(&key, &value);
            }
        }

        // Check if key exists but provider doesn't support writes
        for provider in providers.iter() {
            if provider.has(&key) {
                return Err(SecretsError::WriteNotSupported(format!(
                    "Provider '{}' has the key but doesn't support writes",
                    provider.name()
                )));
            }
        }

        Err(SecretsError::NotFound(format!(
            "Secret '{}' not found in any provider",
            key
        )))
    }

    async fn set(
        &self,
        key: impl Into<SecretKey> + Send,
        value: impl Into<SecretValue> + Send,
    ) -> SecretsResult<SecretWriteResult> {
        let key = key.into();
        let value = value.into();
        let providers = self.providers.read().await;

        // First, try to update in a writable provider that has the key
        for provider in providers.iter() {
            if provider.has(&key) && provider.supports_write() {
                return provider.set(&key, &value);
            }
        }

        // If not found, create in the first writable provider
        for provider in providers.iter() {
            if provider.supports_write() {
                return provider.set(&key, &value);
            }
        }

        Err(SecretsError::NoWritableProviders)
    }

    async fn delete(&self, key: impl Into<SecretKey> + Send) -> SecretsResult<SecretWriteResult> {
        let key = key.into();
        let providers = self.providers.read().await;

        // Find the provider that has this key and supports writes
        for provider in providers.iter() {
            if provider.has(&key) && provider.supports_write() {
                return provider.delete(&key);
            }
        }

        // Check if key exists but provider doesn't support writes
        for provider in providers.iter() {
            if provider.has(&key) {
                return Err(SecretsError::WriteNotSupported(format!(
                    "Provider '{}' has the key but doesn't support writes",
                    provider.name()
                )));
            }
        }

        Err(SecretsError::NotFound(format!(
            "Secret '{}' not found in any provider",
            key
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::EnvSecretProvider;

    #[tokio::test]
    async fn test_service_creation() {
        let service = DefaultSecretService::new();
        assert!(service.providers.read().await.is_empty());
    }

    #[tokio::test]
    async fn test_add_provider() {
        let service = DefaultSecretService::new();
        service
            .add_provider(Arc::new(EnvSecretProvider::new()))
            .await;
        assert_eq!(service.providers.read().await.len(), 1);
    }

    #[tokio::test]
    async fn test_get_from_env() {
        // Set up test environment
        std::env::set_var("TEST_SECRET_KEY", "test_value");

        let service = DefaultSecretService::new();
        service
            .add_provider(Arc::new(EnvSecretProvider::new()))
            .await;

        // Clean API - just pass the key string directly
        let secret = service.get("TEST_SECRET_KEY").await;
        assert!(secret.is_ok());
        assert_eq!(secret.unwrap().value.expose(), "test_value");

        // Clean up
        std::env::remove_var("TEST_SECRET_KEY");
    }

    #[tokio::test]
    async fn test_get_not_found() {
        let service = DefaultSecretService::new();
        service
            .add_provider(Arc::new(EnvSecretProvider::new()))
            .await;

        let secret = service.get("NONEXISTENT_KEY_12345").await;
        assert!(secret.is_err());
    }

    #[tokio::test]
    async fn test_has() {
        std::env::set_var("TEST_HAS_KEY", "value");

        let service = DefaultSecretService::new();
        service
            .add_provider(Arc::new(EnvSecretProvider::new()))
            .await;

        assert!(service.has("TEST_HAS_KEY").await);
        assert!(!service.has("NONEXISTENT").await);

        std::env::remove_var("TEST_HAS_KEY");
    }

    #[tokio::test]
    async fn test_validate() {
        std::env::set_var("TEST_VALIDATE_1", "value1");
        std::env::set_var("TEST_VALIDATE_2", "value2");

        let service = DefaultSecretService::new();
        service
            .add_provider(Arc::new(EnvSecretProvider::new()))
            .await;

        // Should pass - all keys exist
        let result = service
            .validate(&[
                SecretKey::new("TEST_VALIDATE_1"),
                SecretKey::new("TEST_VALIDATE_2"),
            ])
            .await;
        assert!(result.is_ok());

        // Should fail - missing key
        let result = service
            .validate(&[
                SecretKey::new("TEST_VALIDATE_1"),
                SecretKey::new("NONEXISTENT"),
            ])
            .await;
        assert!(result.is_err());

        std::env::remove_var("TEST_VALIDATE_1");
        std::env::remove_var("TEST_VALIDATE_2");
    }
}
