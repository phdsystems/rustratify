//! Secret service trait definition

use async_trait::async_trait;
use secrets_common::{Secret, SecretKey, SecretValue, SecretWriteResult, SecretsResult};
use std::collections::HashMap;

/// Async service trait for secrets management
///
/// This is the main interface consumers use to access secrets.
/// It wraps one or more `SecretProvider` implementations and provides
/// a unified async API.
///
/// # Example
///
/// ```rust,no_run
/// use secrets_api::SecretService;
///
/// // Define your key constants
/// mod keys {
///     pub const MY_API_KEY: &str = "MY_API_KEY";
/// }
///
/// async fn example(service: &impl SecretService) -> Result<(), Box<dyn std::error::Error>> {
///     // Get the secret - just pass the key constant directly
///     let secret = service.get(keys::MY_API_KEY).await?;
///     println!("Got secret from: {}", secret.source);
///
///     Ok(())
/// }
/// ```
#[async_trait]
pub trait SecretService: Send + Sync {
    /// Get a secret by key
    ///
    /// Tries providers in priority order until one returns the secret.
    /// Returns an error if the secret is not found in any provider.
    ///
    /// Accepts any type that can be converted to a SecretKey (e.g., `&str`).
    async fn get(&self, key: impl Into<SecretKey> + Send) -> SecretsResult<Secret>;

    /// Get a secret by key, returning None if not found
    ///
    /// Unlike `get()`, this returns `Ok(None)` if the secret doesn't exist.
    async fn get_opt(&self, key: impl Into<SecretKey> + Send) -> SecretsResult<Option<Secret>>;

    /// Check if a secret exists in any provider
    async fn has(&self, key: impl Into<SecretKey> + Send) -> bool;

    /// Get multiple secrets at once
    ///
    /// Returns a map of found secrets. Secrets not found are omitted.
    async fn get_many(&self, keys: &[SecretKey]) -> SecretsResult<HashMap<SecretKey, Secret>>;

    /// Validate that all required secrets exist
    ///
    /// Returns an error listing any missing secrets.
    async fn validate(&self, required: &[SecretKey]) -> SecretsResult<()>;

    /// Refresh cached secrets from all providers
    async fn refresh(&self) -> SecretsResult<()>;

    /// List all registered provider names
    fn providers(&self) -> Vec<&str>;

    // ===== CRUD Operations =====

    /// Check if any provider supports write operations
    fn supports_write(&self) -> bool;

    /// Create a new secret
    ///
    /// Creates the secret in the first writable provider.
    /// Returns an error if the secret already exists or no writable provider is available.
    async fn create(
        &self,
        key: impl Into<SecretKey> + Send,
        value: impl Into<SecretValue> + Send,
    ) -> SecretsResult<SecretWriteResult>;

    /// Update an existing secret
    ///
    /// Updates the secret in the provider where it exists.
    /// Returns an error if the secret doesn't exist or the provider doesn't support writes.
    async fn update(
        &self,
        key: impl Into<SecretKey> + Send,
        value: impl Into<SecretValue> + Send,
    ) -> SecretsResult<SecretWriteResult>;

    /// Create or update a secret (upsert)
    ///
    /// Creates the secret if it doesn't exist, updates it if it does.
    /// Uses the first writable provider.
    async fn set(
        &self,
        key: impl Into<SecretKey> + Send,
        value: impl Into<SecretValue> + Send,
    ) -> SecretsResult<SecretWriteResult>;

    /// Delete a secret
    ///
    /// Removes the secret from the provider where it exists.
    /// Returns an error if the secret doesn't exist or the provider doesn't support writes.
    async fn delete(&self, key: impl Into<SecretKey> + Send) -> SecretsResult<SecretWriteResult>;
}
