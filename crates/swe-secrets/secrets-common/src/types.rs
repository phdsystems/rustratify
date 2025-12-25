//! Core types for the secrets module

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt::{self, Debug, Formatter};
use std::hash::Hash;
use std::path::PathBuf;
use std::time::Duration;

/// A secret key identifier
///
/// This is a simple wrapper around a string key name.
/// Consumers should define their own key constants.
///
/// # Example
///
/// ```rust
/// use secrets_common::SecretKey;
///
/// // Define constants in your module
/// const OPENAI_API_KEY: &str = "OPENAI_API_KEY";
/// const DATABASE_URL: &str = "DATABASE_URL";
///
/// // Use them with SecretKey
/// let key = SecretKey::new(OPENAI_API_KEY);
/// assert_eq!(key.name(), "OPENAI_API_KEY");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SecretKey(String);

impl SecretKey {
    /// Create a new secret key
    pub fn new(name: impl Into<String>) -> Self {
        SecretKey(name.into())
    }

    /// Get the key name (typically the environment variable name)
    pub fn name(&self) -> &str {
        &self.0
    }
}

impl<T: Into<String>> From<T> for SecretKey {
    fn from(s: T) -> Self {
        SecretKey::new(s)
    }
}

impl fmt::Display for SecretKey {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Wrapper that prevents accidental logging of secret values
#[derive(Clone, Serialize, Deserialize)]
pub struct SecretValue(String);

impl SecretValue {
    /// Create a new secret value
    pub fn new(value: impl Into<String>) -> Self {
        SecretValue(value.into())
    }

    /// Expose the secret value (use with caution)
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// Expose the secret value as owned String
    pub fn expose_owned(self) -> String {
        self.0
    }

    /// Check if the secret value is empty
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Get the length of the secret value
    pub fn len(&self) -> usize {
        self.0.len()
    }
}

impl Debug for SecretValue {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "SecretValue(***)")
    }
}

impl PartialEq for SecretValue {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Eq for SecretValue {}

impl<T: Into<String>> From<T> for SecretValue {
    fn from(s: T) -> Self {
        SecretValue::new(s)
    }
}

/// Source of a secret
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SecretSource {
    /// From environment variable
    Environment,
    /// From .env file
    DotEnv(PathBuf),
    /// From OS keychain (macOS Keychain, Windows Credential Manager, Linux Secret Service)
    Keychain,
    /// From AWS Secrets Manager
    AwsSecretsManager,
    /// From GCP Secret Manager
    GcpSecretManager,
    /// From Azure Key Vault
    AzureKeyVault,
    /// From HashiCorp Vault
    HashiCorpVault,
    /// From memory/cache
    Cache,
    /// Unknown source
    Unknown,
}

impl fmt::Display for SecretSource {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            SecretSource::Environment => write!(f, "environment"),
            SecretSource::DotEnv(path) => write!(f, "dotenv:{}", path.display()),
            SecretSource::Keychain => write!(f, "keychain"),
            SecretSource::AwsSecretsManager => write!(f, "aws-secrets-manager"),
            SecretSource::GcpSecretManager => write!(f, "gcp-secret-manager"),
            SecretSource::AzureKeyVault => write!(f, "azure-key-vault"),
            SecretSource::HashiCorpVault => write!(f, "hashicorp-vault"),
            SecretSource::Cache => write!(f, "cache"),
            SecretSource::Unknown => write!(f, "unknown"),
        }
    }
}

/// A secret with metadata
#[derive(Debug, Clone)]
pub struct Secret {
    /// The secret key
    pub key: SecretKey,
    /// The secret value
    pub value: SecretValue,
    /// Where the secret came from
    pub source: SecretSource,
    /// When the secret expires (if applicable)
    pub expires_at: Option<DateTime<Utc>>,
}

impl Secret {
    /// Create a new secret
    pub fn new(key: SecretKey, value: SecretValue, source: SecretSource) -> Self {
        Self {
            key,
            value,
            source,
            expires_at: None,
        }
    }

    /// Create a new secret with expiration
    pub fn with_expiry(mut self, expires_at: DateTime<Utc>) -> Self {
        self.expires_at = Some(expires_at);
        self
    }

    /// Check if the secret has expired
    pub fn is_expired(&self) -> bool {
        self.expires_at
            .map(|exp| exp < Utc::now())
            .unwrap_or(false)
    }
}

/// Configuration for secret providers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecretsConfig {
    /// How long to cache secrets
    #[serde(with = "humantime_serde", default)]
    pub cache_ttl: Option<Duration>,

    /// Refresh secrets this long before they expire
    #[serde(with = "humantime_serde", default)]
    pub refresh_before_expiry: Option<Duration>,

    /// Fall back to environment variables if provider fails
    #[serde(default = "default_true")]
    pub fallback_to_env: bool,
}

fn default_true() -> bool {
    true
}

impl Default for SecretsConfig {
    fn default() -> Self {
        Self {
            cache_ttl: Some(Duration::from_secs(300)), // 5 minutes
            refresh_before_expiry: Some(Duration::from_secs(60)), // 1 minute
            fallback_to_env: true,
        }
    }
}

/// Type of CRUD operation performed
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CrudOperation {
    /// Secret was created
    Create,
    /// Secret was updated
    Update,
    /// Secret was deleted
    Delete,
}

impl fmt::Display for CrudOperation {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            CrudOperation::Create => write!(f, "create"),
            CrudOperation::Update => write!(f, "update"),
            CrudOperation::Delete => write!(f, "delete"),
        }
    }
}

/// Result of a write operation
#[derive(Debug, Clone)]
pub struct SecretWriteResult {
    /// The key that was modified
    pub key: SecretKey,
    /// The operation performed
    pub operation: CrudOperation,
    /// Where the secret was written
    pub source: SecretSource,
    /// When the operation occurred
    pub timestamp: DateTime<Utc>,
}

impl SecretWriteResult {
    /// Create a new write result
    pub fn new(key: SecretKey, operation: CrudOperation, source: SecretSource) -> Self {
        Self {
            key,
            operation,
            source,
            timestamp: Utc::now(),
        }
    }
}

/// Helper module for Duration serialization
mod humantime_serde {
    use serde::{Deserialize, Deserializer, Serializer};
    use std::time::Duration;

    pub fn serialize<S>(duration: &Option<Duration>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match duration {
            Some(d) => serializer.serialize_some(&d.as_secs()),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<Duration>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let secs: Option<u64> = Option::deserialize(deserializer)?;
        Ok(secs.map(Duration::from_secs))
    }
}
