//! HashiCorp Vault / OpenBao secret provider
//!
//! Provides secret storage using HashiCorp Vault or OpenBao (the open-source fork):
//! - HashiCorp Vault (BSL 1.1 licensed, v1.15+)
//! - OpenBao (MPL 2.0 licensed, community fork)
//!
//! Both use the same API, so this provider works with either.
//!
//! # Configuration
//!
//! Set these environment variables:
//! - `VAULT_ADDR`: Vault server address (e.g., `http://127.0.0.1:8200`)
//! - `VAULT_TOKEN`: Authentication token
//!
//! Or use the builder for programmatic configuration.
//!
//! # Example
//!
//! ```rust,ignore
//! use secrets_core::VaultProvider;
//!
//! // From environment variables
//! let provider = VaultProvider::from_env()?;
//!
//! // Or configure explicitly
//! let provider = VaultProvider::builder()
//!     .address("http://vault.example.com:8200")
//!     .token("hvs.XXXXX")
//!     .mount("secret")
//!     .build()?;
//! ```

use rustboot_macros::retry;
use rustboot_resilience::RetryConfig;
use secrets_spi::{
    CrudOperation, Secret, SecretKey, SecretSource, SecretValue, SecretWriteResult, SecretsError,
    SecretsResult, SecretProvider,
};
use std::collections::HashMap;
use std::sync::RwLock;
use vaultrs::client::{VaultClient, VaultClientSettingsBuilder};
use vaultrs::kv2;

/// Default KV2 secrets engine mount path
const DEFAULT_MOUNT: &str = "secret";

/// Default path prefix for secrets within the mount
const DEFAULT_PATH_PREFIX: &str = "swe-studio";

/// Environment variable for Vault address
const ENV_VAULT_ADDR: &str = "VAULT_ADDR";

/// Environment variable for Vault token
const ENV_VAULT_TOKEN: &str = "VAULT_TOKEN";

/// Secret provider that uses HashiCorp Vault or OpenBao
pub struct VaultProvider {
    /// Vault client
    client: VaultClient,
    /// KV2 mount path (e.g., "secret")
    mount: String,
    /// Path prefix within the mount (e.g., "swe-studio")
    path_prefix: String,
    /// Cache of known keys (for list_keys support)
    known_keys: RwLock<Vec<String>>,
    /// Retry configuration for network operations
    retry_config: RetryConfig,
}

impl std::fmt::Debug for VaultProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VaultProvider")
            .field("mount", &self.mount)
            .field("path_prefix", &self.path_prefix)
            .field("known_keys", &self.known_keys)
            .finish_non_exhaustive()
    }
}

/// Builder for VaultProvider
#[derive(Debug)]
pub struct VaultProviderBuilder {
    address: Option<String>,
    token: Option<String>,
    mount: Option<String>,
    path_prefix: Option<String>,
    namespace: Option<String>,
    retry_config: RetryConfig,
}

impl Default for VaultProviderBuilder {
    fn default() -> Self {
        Self {
            address: None,
            token: None,
            mount: None,
            path_prefix: None,
            namespace: None,
            retry_config: RetryConfig::default(),
        }
    }
}

impl VaultProviderBuilder {
    /// Create a new builder
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the Vault server address
    pub fn address(mut self, address: impl Into<String>) -> Self {
        self.address = Some(address.into());
        self
    }

    /// Set the authentication token
    pub fn token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    /// Set the KV2 mount path (default: "secret")
    pub fn mount(mut self, mount: impl Into<String>) -> Self {
        self.mount = Some(mount.into());
        self
    }

    /// Set the path prefix for secrets (default: "swe-studio")
    pub fn path_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.path_prefix = Some(prefix.into());
        self
    }

    /// Set the Vault namespace (Enterprise/HCP feature)
    pub fn namespace(mut self, namespace: impl Into<String>) -> Self {
        self.namespace = Some(namespace.into());
        self
    }

    /// Set the retry configuration for network operations
    pub fn with_retry_config(mut self, config: RetryConfig) -> Self {
        self.retry_config = config;
        self
    }

    /// Build the VaultProvider
    pub fn build(self) -> SecretsResult<VaultProvider> {
        let address = self.address.ok_or_else(|| {
            SecretsError::ProviderError("Vault address is required".to_string())
        })?;

        let token = self.token.ok_or_else(|| {
            SecretsError::ProviderError("Vault token is required".to_string())
        })?;

        let mut settings = VaultClientSettingsBuilder::default();
        settings.address(&address).token(&token);

        if let Some(ns) = self.namespace {
            settings.namespace(Some(ns));
        }

        let client_settings = settings.build().map_err(|e| {
            SecretsError::ProviderError(format!("Failed to build Vault client settings: {}", e))
        })?;

        let client = VaultClient::new(client_settings).map_err(|e| {
            SecretsError::ProviderError(format!("Failed to create Vault client: {}", e))
        })?;

        Ok(VaultProvider {
            client,
            mount: self.mount.unwrap_or_else(|| DEFAULT_MOUNT.to_string()),
            path_prefix: self.path_prefix.unwrap_or_else(|| DEFAULT_PATH_PREFIX.to_string()),
            known_keys: RwLock::new(Vec::new()),
            retry_config: self.retry_config,
        })
    }
}

impl VaultProvider {
    /// Create a new builder
    pub fn builder() -> VaultProviderBuilder {
        VaultProviderBuilder::new()
    }

    /// Get reference to the retry configuration
    pub fn retry_config(&self) -> &RetryConfig {
        &self.retry_config
    }

    /// Create a VaultProvider from environment variables
    ///
    /// Reads:
    /// - `VAULT_ADDR`: Vault server address
    /// - `VAULT_TOKEN`: Authentication token
    pub fn from_env() -> SecretsResult<Self> {
        let address = std::env::var(ENV_VAULT_ADDR).map_err(|_| {
            SecretsError::ProviderError(format!(
                "{} environment variable not set",
                ENV_VAULT_ADDR
            ))
        })?;

        let token = std::env::var(ENV_VAULT_TOKEN).map_err(|_| {
            SecretsError::ProviderError(format!(
                "{} environment variable not set",
                ENV_VAULT_TOKEN
            ))
        })?;

        Self::builder().address(address).token(token).build()
    }

    /// Create a VaultProvider with explicit configuration
    pub fn new(address: impl Into<String>, token: impl Into<String>) -> SecretsResult<Self> {
        Self::builder()
            .address(address)
            .token(token)
            .build()
    }

    /// Get the full path for a secret key
    fn secret_path(&self, key: &SecretKey) -> String {
        format!("{}/{}", self.path_prefix, key.name())
    }

    /// Track a key as known (for list_keys support)
    fn track_key(&self, key: &str) {
        if let Ok(mut keys) = self.known_keys.write() {
            if !keys.contains(&key.to_string()) {
                keys.push(key.to_string());
            }
        }
    }

    /// Remove a key from tracking
    fn untrack_key(&self, key: &str) {
        if let Ok(mut keys) = self.known_keys.write() {
            keys.retain(|k| k != key);
        }
    }

    /// Check if the Vault server is accessible
    pub async fn health_check(&self) -> SecretsResult<bool> {
        Self::health_check_with_retry(&self.client, &self.retry_config).await
    }
}

// Async methods with retry support
impl VaultProvider {
    #[retry(config_param = "config", retryable = true, name = "vault.health")]
    async fn health_check_with_retry(
        client: &VaultClient,
        config: &RetryConfig,
    ) -> SecretsResult<bool> {
        match vaultrs::sys::health(client).await {
            Ok(health) => {
                tracing::debug!(
                    initialized = health.initialized,
                    sealed = health.sealed,
                    "Vault health check passed"
                );
                Ok(!health.sealed && health.initialized)
            }
            Err(e) => {
                tracing::warn!(error = %e, "Vault health check failed");
                Err(SecretsError::Network(format!(
                    "Vault health check failed: {}",
                    e
                )))
            }
        }
    }

    #[retry(config_param = "config", retryable = true, name = "vault.read")]
    async fn read_with_retry(
        client: &VaultClient,
        mount: &str,
        path: &str,
        config: &RetryConfig,
    ) -> Result<HashMap<String, String>, SecretsError> {
        kv2::read(client, mount, path)
            .await
            .map_err(|e| SecretsError::Network(format!("Vault read failed: {}", e)))
    }

    #[retry(config_param = "config", retryable = true, name = "vault.list")]
    async fn list_with_retry(
        client: &VaultClient,
        mount: &str,
        path: &str,
        config: &RetryConfig,
    ) -> Result<Vec<String>, SecretsError> {
        kv2::list(client, mount, path)
            .await
            .map_err(|e| SecretsError::Network(format!("Vault list failed: {}", e)))
    }

    #[retry(config_param = "config", retryable = true, name = "vault.write")]
    async fn write_with_retry(
        client: &VaultClient,
        mount: &str,
        path: &str,
        data: &HashMap<String, String>,
        config: &RetryConfig,
    ) -> SecretsResult<()> {
        kv2::set(client, mount, path, data)
            .await
            .map(|_| ()) // Discard the metadata, we just need success/failure
            .map_err(|e| SecretsError::Network(format!("Vault write failed: {}", e)))
    }

    #[retry(config_param = "config", retryable = true, name = "vault.delete")]
    async fn delete_with_retry(
        client: &VaultClient,
        mount: &str,
        path: &str,
        config: &RetryConfig,
    ) -> SecretsResult<()> {
        kv2::delete_latest(client, mount, path)
            .await
            .map_err(|e| SecretsError::Network(format!("Vault delete failed: {}", e)))
    }
}

impl SecretProvider for VaultProvider {
    fn name(&self) -> &str {
        "vault"
    }

    fn is_configured(&self) -> bool {
        // Client was created successfully, so we're configured
        true
    }

    fn get(&self, key: &SecretKey) -> SecretsResult<Option<Secret>> {
        let path = self.secret_path(key);
        let mount = self.mount.clone();
        let client = &self.client;
        let config = &self.retry_config;

        // Block on the async operation with retry
        let result = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                Self::read_with_retry(client, &mount, &path, config).await
            })
        });

        match result {
            Ok(data) => {
                // KV2 stores data as key-value pairs; we use "value" as the standard key
                if let Some(value) = data.get("value") {
                    tracing::debug!(provider = "vault", key = %key, "Secret found");
                    self.track_key(key.name());
                    Ok(Some(Secret::new(
                        key.clone(),
                        SecretValue::new(value.clone()),
                        SecretSource::HashiCorpVault,
                    )))
                } else {
                    tracing::debug!(provider = "vault", key = %key, "Secret found but no 'value' field");
                    Ok(None)
                }
            }
            Err(e) => {
                let err_str = format!("{:?}", e);
                // Check if it's a "not found" error
                if err_str.contains("404") || err_str.contains("not found") {
                    tracing::debug!(provider = "vault", key = %key, "Secret not found");
                    Ok(None)
                } else {
                    tracing::warn!(provider = "vault", key = %key, error = %e, "Failed to get secret");
                    Err(e)
                }
            }
        }
    }

    fn has(&self, key: &SecretKey) -> bool {
        self.get(key).map(|opt| opt.is_some()).unwrap_or(false)
    }

    fn list_keys(&self) -> SecretsResult<Vec<SecretKey>> {
        let mount = self.mount.clone();
        let path_prefix = self.path_prefix.clone();
        let client = &self.client;
        let config = &self.retry_config;

        // Block on the async operation with retry
        let result = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                Self::list_with_retry(client, &mount, &path_prefix, config).await
            })
        });

        match result {
            Ok(keys) => {
                // Update tracked keys
                if let Ok(mut tracked) = self.known_keys.write() {
                    *tracked = keys.clone();
                }
                Ok(keys.into_iter().map(SecretKey::new).collect())
            }
            Err(e) => {
                let err_str = format!("{:?}", e);
                if err_str.contains("404") {
                    // No keys found
                    Ok(Vec::new())
                } else {
                    // Fall back to tracked keys on error
                    tracing::warn!(provider = "vault", error = %e, "Failed to list keys, using cache");
                    let keys = self
                        .known_keys
                        .read()
                        .map_err(|e| SecretsError::ProviderError(format!("Lock poisoned: {}", e)))?;
                    Ok(keys.iter().map(|k| SecretKey::new(k.clone())).collect())
                }
            }
        }
    }

    fn priority(&self) -> u32 {
        // Vault has higher priority than keychain (lower number = higher priority)
        // Vault: 25, Keychain: 50, Env: 200
        25
    }

    fn supports_write(&self) -> bool {
        true
    }

    fn create(&self, key: &SecretKey, value: &SecretValue) -> SecretsResult<SecretWriteResult> {
        // Check if it already exists
        if self.has(key) {
            return Err(SecretsError::AlreadyExists(key.name().to_string()));
        }
        self.set(key, value)
    }

    fn update(&self, key: &SecretKey, value: &SecretValue) -> SecretsResult<SecretWriteResult> {
        // Check if it exists
        if !self.has(key) {
            return Err(SecretsError::NotFound(key.name().to_string()));
        }
        self.set(key, value)
    }

    fn set(&self, key: &SecretKey, value: &SecretValue) -> SecretsResult<SecretWriteResult> {
        let path = self.secret_path(key);
        let mount = self.mount.clone();
        let client = &self.client;
        let config = &self.retry_config;
        let existed = self.has(key);

        // Create the secret data with "value" as the key
        let mut data = HashMap::new();
        data.insert("value".to_string(), value.expose().to_string());

        // Block on the async operation with retry
        let result = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                Self::write_with_retry(client, &mount, &path, &data, config).await
            })
        });

        match result {
            Ok(_) => {
                self.track_key(key.name());
                tracing::info!(provider = "vault", key = %key, "Secret saved");

                Ok(SecretWriteResult::new(
                    key.clone(),
                    if existed {
                        CrudOperation::Update
                    } else {
                        CrudOperation::Create
                    },
                    SecretSource::HashiCorpVault,
                ))
            }
            Err(e) => {
                tracing::error!(provider = "vault", key = %key, error = %e, "Failed to set secret");
                Err(e)
            }
        }
    }

    fn delete(&self, key: &SecretKey) -> SecretsResult<SecretWriteResult> {
        let path = self.secret_path(key);
        let mount = self.mount.clone();
        let client = &self.client;
        let config = &self.retry_config;

        // First check if it exists
        if !self.has(key) {
            return Err(SecretsError::NotFound(key.name().to_string()));
        }

        // Block on the async operation with retry
        let result = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                Self::delete_with_retry(client, &mount, &path, config).await
            })
        });

        match result {
            Ok(_) => {
                self.untrack_key(key.name());
                tracing::info!(provider = "vault", key = %key, "Secret deleted");

                Ok(SecretWriteResult::new(
                    key.clone(),
                    CrudOperation::Delete,
                    SecretSource::HashiCorpVault,
                ))
            }
            Err(e) => {
                tracing::error!(provider = "vault", key = %key, error = %e, "Failed to delete secret");
                Err(e)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_missing_address() {
        let result = VaultProvider::builder().token("test-token").build();
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(format!("{}", err).contains("address"));
    }

    #[test]
    fn test_builder_missing_token() {
        let result = VaultProvider::builder()
            .address("http://localhost:8200")
            .build();
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(format!("{}", err).contains("token"));
    }

    #[test]
    fn test_builder_with_all_options() {
        let result = VaultProvider::builder()
            .address("http://localhost:8200")
            .token("test-token")
            .mount("kv")
            .path_prefix("myapp")
            .namespace("admin")
            .build();

        assert!(result.is_ok());
        let provider = result.unwrap();
        assert_eq!(provider.mount, "kv");
        assert_eq!(provider.path_prefix, "myapp");
    }

    #[test]
    fn test_provider_name() {
        let provider = VaultProvider::builder()
            .address("http://localhost:8200")
            .token("test-token")
            .build()
            .unwrap();
        assert_eq!(provider.name(), "vault");
    }

    #[test]
    fn test_provider_priority() {
        let provider = VaultProvider::builder()
            .address("http://localhost:8200")
            .token("test-token")
            .build()
            .unwrap();
        // Vault should have higher priority (lower number) than keychain (50) and env (200)
        assert!(provider.priority() < 50);
    }

    #[test]
    fn test_supports_write() {
        let provider = VaultProvider::builder()
            .address("http://localhost:8200")
            .token("test-token")
            .build()
            .unwrap();
        assert!(provider.supports_write());
    }

    #[test]
    fn test_secret_path() {
        let provider = VaultProvider::builder()
            .address("http://localhost:8200")
            .token("test-token")
            .path_prefix("myapp")
            .build()
            .unwrap();
        assert_eq!(
            provider.secret_path(&SecretKey::new("API_KEY")),
            "myapp/API_KEY"
        );
    }

    #[test]
    fn test_from_env_missing_addr() {
        // Clear env vars to ensure test isolation
        std::env::remove_var(ENV_VAULT_ADDR);
        std::env::remove_var(ENV_VAULT_TOKEN);

        let result = VaultProvider::from_env();
        assert!(result.is_err());
    }

    // Note: Integration tests requiring a running Vault server are in integration/
}
