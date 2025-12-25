//! Secret provider trait definition

use secrets_common::{Secret, SecretKey, SecretValue, SecretWriteResult, SecretsResult};
use std::fmt::Debug;

/// Trait for secret providers
///
/// Providers are responsible for fetching secrets from a specific source
/// (environment variables, .env files, cloud secret managers, etc.)
pub trait SecretProvider: Send + Sync + Debug {
    /// Get the provider name (e.g., "env", "dotenv", "aws", "vault")
    fn name(&self) -> &str;

    /// Check if the provider is configured and ready to use
    fn is_configured(&self) -> bool;

    /// Get a secret by key
    ///
    /// Returns `Ok(Some(secret))` if found, `Ok(None)` if not found,
    /// or `Err` if there was an error fetching the secret.
    fn get(&self, key: &SecretKey) -> SecretsResult<Option<Secret>>;

    /// Check if a secret exists
    ///
    /// Default implementation calls `get()` and checks if it returns `Some`.
    fn has(&self, key: &SecretKey) -> bool {
        self.get(key).map(|s| s.is_some()).unwrap_or(false)
    }

    /// List available secret keys (if supported by the provider)
    ///
    /// Not all providers support listing keys. Default returns empty vec.
    fn list_keys(&self) -> SecretsResult<Vec<SecretKey>> {
        Ok(vec![])
    }

    /// Get the provider priority (lower = higher priority)
    ///
    /// When multiple providers have the same secret, the one with
    /// lower priority value is used first. Default is 100.
    fn priority(&self) -> u32 {
        100
    }

    /// Refresh any cached data in the provider
    ///
    /// Default implementation does nothing.
    fn refresh(&self) -> SecretsResult<()> {
        Ok(())
    }

    /// Check if this provider supports write operations
    ///
    /// Default implementation returns false.
    fn supports_write(&self) -> bool {
        false
    }

    /// Create a new secret
    ///
    /// Returns an error if the secret already exists or if writes are not supported.
    /// Default implementation returns WriteNotSupported error.
    fn create(&self, _key: &SecretKey, _value: &SecretValue) -> SecretsResult<SecretWriteResult> {
        Err(secrets_common::SecretsError::WriteNotSupported(
            format!("Provider '{}' does not support write operations", self.name())
        ))
    }

    /// Update an existing secret
    ///
    /// Returns an error if the secret doesn't exist or if writes are not supported.
    /// Default implementation returns WriteNotSupported error.
    fn update(&self, _key: &SecretKey, _value: &SecretValue) -> SecretsResult<SecretWriteResult> {
        Err(secrets_common::SecretsError::WriteNotSupported(
            format!("Provider '{}' does not support write operations", self.name())
        ))
    }

    /// Create or update a secret (upsert)
    ///
    /// Creates the secret if it doesn't exist, updates it if it does.
    /// Default implementation returns WriteNotSupported error.
    fn set(&self, _key: &SecretKey, _value: &SecretValue) -> SecretsResult<SecretWriteResult> {
        Err(secrets_common::SecretsError::WriteNotSupported(
            format!("Provider '{}' does not support write operations", self.name())
        ))
    }

    /// Delete a secret
    ///
    /// Returns an error if the secret doesn't exist or if writes are not supported.
    /// Default implementation returns WriteNotSupported error.
    fn delete(&self, _key: &SecretKey) -> SecretsResult<SecretWriteResult> {
        Err(secrets_common::SecretsError::WriteNotSupported(
            format!("Provider '{}' does not support write operations", self.name())
        ))
    }
}

/// Trait for providers that support write operations
///
/// This is a marker trait that combines SecretProvider with write capabilities.
/// Providers implementing this trait must override the create/update/delete methods.
pub trait WritableSecretProvider: SecretProvider {
    /// Create a new secret (required implementation)
    fn write_create(&self, key: &SecretKey, value: &SecretValue) -> SecretsResult<SecretWriteResult>;

    /// Update an existing secret (required implementation)
    fn write_update(&self, key: &SecretKey, value: &SecretValue) -> SecretsResult<SecretWriteResult>;

    /// Create or update a secret (required implementation)
    fn write_set(&self, key: &SecretKey, value: &SecretValue) -> SecretsResult<SecretWriteResult>;

    /// Delete a secret (required implementation)
    fn write_delete(&self, key: &SecretKey) -> SecretsResult<SecretWriteResult>;
}
