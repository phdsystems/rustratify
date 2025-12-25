//! OS Keychain secret provider
//!
//! Provides secure secret storage using the operating system's native keychain:
//! - macOS: Keychain Services
//! - Windows: Credential Manager
//! - Linux: Secret Service (GNOME Keyring, KWallet, etc.)

use keyring::Entry;
use secrets_common::{
    CrudOperation, Secret, SecretKey, SecretSource, SecretValue, SecretWriteResult, SecretsError,
    SecretsResult,
};
use secrets_spi::SecretProvider;
use std::sync::RwLock;

/// Default service name for keychain entries
const DEFAULT_SERVICE: &str = "swe-studio";

/// Secret provider that uses the OS keychain for secure storage
#[derive(Debug)]
pub struct KeychainProvider {
    /// Service name used for keychain entries (like an app identifier)
    service: String,
    /// Cache of known keys (keychain doesn't support listing)
    known_keys: RwLock<Vec<String>>,
}

impl KeychainProvider {
    /// Create a new keychain provider with default service name
    pub fn new() -> Self {
        Self {
            service: DEFAULT_SERVICE.to_string(),
            known_keys: RwLock::new(Vec::new()),
        }
    }

    /// Create a keychain provider with a custom service name
    ///
    /// The service name acts as a namespace for your secrets in the keychain.
    pub fn with_service(service: impl Into<String>) -> Self {
        Self {
            service: service.into(),
            known_keys: RwLock::new(Vec::new()),
        }
    }

    /// Get the keyring Entry for a given key
    fn entry(&self, key: &SecretKey) -> Result<Entry, SecretsError> {
        Entry::new(&self.service, key.name()).map_err(|e| {
            SecretsError::ProviderError(format!("Failed to create keychain entry: {}", e))
        })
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
}

impl Default for KeychainProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl SecretProvider for KeychainProvider {
    fn name(&self) -> &str {
        "keychain"
    }

    fn is_configured(&self) -> bool {
        // Keychain is always available on supported platforms
        true
    }

    fn get(&self, key: &SecretKey) -> SecretsResult<Option<Secret>> {
        let entry = self.entry(key)?;

        match entry.get_password() {
            Ok(value) => {
                tracing::debug!(provider = "keychain", key = %key, "Secret found");
                self.track_key(key.name());
                Ok(Some(Secret::new(
                    key.clone(),
                    SecretValue::new(value),
                    SecretSource::Keychain,
                )))
            }
            Err(keyring::Error::NoEntry) => {
                tracing::debug!(provider = "keychain", key = %key, "Secret not found");
                Ok(None)
            }
            Err(e) => {
                tracing::warn!(provider = "keychain", key = %key, error = %e, "Failed to get secret");
                Err(SecretsError::ProviderError(format!(
                    "Keychain access failed: {}",
                    e
                )))
            }
        }
    }

    fn has(&self, key: &SecretKey) -> bool {
        self.entry(key)
            .and_then(|e| {
                e.get_password()
                    .map(|_| true)
                    .map_err(|e| SecretsError::ProviderError(e.to_string()))
            })
            .unwrap_or(false)
    }

    fn list_keys(&self) -> SecretsResult<Vec<SecretKey>> {
        // Keychain doesn't support listing, so we return tracked keys
        let keys = self
            .known_keys
            .read()
            .map_err(|e| SecretsError::ProviderError(format!("Lock poisoned: {}", e)))?;
        Ok(keys.iter().map(|k| SecretKey::new(k.clone())).collect())
    }

    fn priority(&self) -> u32 {
        // Keychain has higher priority than env vars (lower number = higher priority)
        50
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
        let entry = self.entry(key)?;
        let existed = self.has(key);

        entry.set_password(value.expose()).map_err(|e| {
            SecretsError::ProviderError(format!("Failed to set keychain entry: {}", e))
        })?;

        self.track_key(key.name());
        tracing::info!(provider = "keychain", key = %key, "Secret saved");

        Ok(SecretWriteResult::new(
            key.clone(),
            if existed {
                CrudOperation::Update
            } else {
                CrudOperation::Create
            },
            SecretSource::Keychain,
        ))
    }

    fn delete(&self, key: &SecretKey) -> SecretsResult<SecretWriteResult> {
        let entry = self.entry(key)?;

        match entry.delete_credential() {
            Ok(()) => {
                self.untrack_key(key.name());
                tracing::info!(provider = "keychain", key = %key, "Secret deleted");
                Ok(SecretWriteResult::new(
                    key.clone(),
                    CrudOperation::Delete,
                    SecretSource::Keychain,
                ))
            }
            Err(keyring::Error::NoEntry) => Err(SecretsError::NotFound(key.name().to_string())),
            Err(e) => Err(SecretsError::ProviderError(format!(
                "Failed to delete keychain entry: {}",
                e
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_provider_name() {
        let provider = KeychainProvider::new();
        assert_eq!(provider.name(), "keychain");
    }

    #[test]
    fn test_provider_priority() {
        let provider = KeychainProvider::new();
        // Keychain should have higher priority than env (200)
        assert!(provider.priority() < 200);
    }

    #[test]
    fn test_supports_write() {
        let provider = KeychainProvider::new();
        assert!(provider.supports_write());
    }

    #[test]
    fn test_custom_service() {
        let provider = KeychainProvider::with_service("my-app");
        assert_eq!(provider.service, "my-app");
    }

    // Note: Full CRUD tests require actual keychain access and are in integration tests
}
