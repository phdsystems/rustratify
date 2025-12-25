//! # swe-secrets
//!
//! Unified secrets management for swe-studio.
//!
//! This crate provides a simple API to load secrets from various sources:
//! - Environment variables
//! - `.env` files
//! - Cloud secret managers (AWS, GCP, Azure, Vault) - via feature flags
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use swe_secrets::{from_env, SecretService};
//!
//! // Define your module's key constants
//! const OPENAI_API_KEY: &str = "OPENAI_API_KEY";
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // Load secrets from environment variables
//!     let secrets = from_env().await?;
//!
//!     // Get a specific secret - just pass the key constant directly
//!     let openai_key = secrets.get(OPENAI_API_KEY).await?;
//!     println!("Got OpenAI key from: {}", openai_key.source);
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Using .env Files
//!
//! ```rust,no_run
//! use swe_secrets::{from_dotenv, SecretKey, SecretService};
//!
//! // Define your module's key constants
//! const OPENAI_API_KEY: &str = "OPENAI_API_KEY";
//! const ANTHROPIC_API_KEY: &str = "ANTHROPIC_API_KEY";
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // Load from .env file (falls back to env vars)
//!     let secrets = from_dotenv().await?;
//!
//!     // Validate required secrets exist
//!     secrets.validate(&[
//!         SecretKey::new(OPENAI_API_KEY),
//!         SecretKey::new(ANTHROPIC_API_KEY),
//!     ]).await?;
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Using the Builder
//!
//! ```rust,no_run
//! use swe_secrets::SecretServiceBuilder;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let secrets = SecretServiceBuilder::new()
//!         .with_dotenv(".env.local")
//!         .with_env()
//!         .build()
//!         .await?;
//!
//!     Ok(())
//! }
//! ```

use std::sync::Arc;

// Re-export all public types from common
pub use secrets_common::{
    CrudOperation, Secret, SecretKey, SecretSource, SecretValue, SecretWriteResult, SecretsConfig,
    SecretsError, SecretsResult,
};

// Re-export traits
pub use secrets_api::SecretService;
pub use secrets_spi::{SecretProvider, WritableSecretProvider};

// Re-export implementations
pub use secrets_core::{DefaultSecretService, EnvSecretProvider};

#[cfg(feature = "dotenv")]
pub use secrets_core::{DotEnvProvider, EnvFile};

#[cfg(feature = "keychain")]
pub use secrets_core::KeychainProvider;

#[cfg(feature = "vault")]
pub use secrets_core::{VaultProvider, VaultProviderBuilder};

/// Create a secret service that reads from environment variables
///
/// This is the simplest way to get started. The service will look up
/// secrets using the key name as the environment variable name.
///
/// # Example
///
/// ```rust,no_run
/// use swe_secrets::{from_env, SecretService};
///
/// #[tokio::main]
/// async fn main() -> swe_secrets::SecretsResult<()> {
///     let secrets = from_env().await?;
///     let key = secrets.get("OPENAI_API_KEY").await?;
///     Ok(())
/// }
/// ```
pub async fn from_env() -> SecretsResult<DefaultSecretService> {
    let service = DefaultSecretService::new();
    service.add_provider(Arc::new(EnvSecretProvider::new())).await;
    Ok(service)
}

/// Create a secret service that reads from .env file and environment variables
///
/// The service will first look in the `.env` file in the current directory,
/// then fall back to environment variables.
///
/// # Example
///
/// ```rust,no_run
/// use swe_secrets::{from_dotenv, SecretService};
///
/// #[tokio::main]
/// async fn main() -> swe_secrets::SecretsResult<()> {
///     let secrets = from_dotenv().await?;
///     let key = secrets.get("OPENAI_API_KEY").await?;
///     Ok(())
/// }
/// ```
#[cfg(feature = "dotenv")]
pub async fn from_dotenv() -> SecretsResult<DefaultSecretService> {
    let service = DefaultSecretService::new();

    // Try to add dotenv provider (optional - may not exist)
    if let Ok(dotenv) = DotEnvProvider::from_default() {
        service.add_provider(Arc::new(dotenv)).await;
    }

    // Always add env provider as fallback
    service.add_provider(Arc::new(EnvSecretProvider::new())).await;

    Ok(service)
}

/// Create a secret service that uses the OS keychain for secure storage
///
/// This is the recommended approach for local development. Secrets are stored
/// securely in the operating system's native credential store:
/// - macOS: Keychain Services
/// - Windows: Credential Manager
/// - Linux: Secret Service (GNOME Keyring, KWallet)
///
/// The service falls back to environment variables if keychain access fails.
///
/// # Example
///
/// ```rust,no_run
/// use swe_secrets::{from_keychain, SecretService};
///
/// #[tokio::main]
/// async fn main() -> swe_secrets::SecretsResult<()> {
///     let secrets = from_keychain().await?;
///
///     // Store a secret securely
///     secrets.set("OPENAI_API_KEY", "sk-...").await?;
///
///     // Retrieve it later
///     let key = secrets.get("OPENAI_API_KEY").await?;
///     Ok(())
/// }
/// ```
#[cfg(feature = "keychain")]
pub async fn from_keychain() -> SecretsResult<DefaultSecretService> {
    let service = DefaultSecretService::new();

    // Add keychain provider (highest priority)
    service.add_provider(Arc::new(KeychainProvider::new())).await;

    // Add env provider as fallback
    service.add_provider(Arc::new(EnvSecretProvider::new())).await;

    Ok(service)
}

/// Create a secret service that uses HashiCorp Vault or OpenBao
///
/// This requires `VAULT_ADDR` and `VAULT_TOKEN` environment variables to be set.
/// Works with both HashiCorp Vault (BSL 1.1) and OpenBao (MPL 2.0, the open-source fork).
///
/// The service falls back to environment variables if Vault access fails.
///
/// # Example
///
/// ```rust,no_run
/// use swe_secrets::{from_vault, SecretService};
///
/// #[tokio::main]
/// async fn main() -> swe_secrets::SecretsResult<()> {
///     // Requires VAULT_ADDR and VAULT_TOKEN env vars
///     let secrets = from_vault().await?;
///
///     // Store a secret in Vault
///     secrets.set("OPENAI_API_KEY", "sk-...").await?;
///
///     // Retrieve it later
///     let key = secrets.get("OPENAI_API_KEY").await?;
///     Ok(())
/// }
/// ```
#[cfg(feature = "vault")]
pub async fn from_vault() -> SecretsResult<DefaultSecretService> {
    let service = DefaultSecretService::new();

    // Add vault provider (highest priority)
    let vault = VaultProvider::from_env()?;
    service.add_provider(Arc::new(vault)).await;

    // Add env provider as fallback
    service.add_provider(Arc::new(EnvSecretProvider::new())).await;

    Ok(service)
}

/// Builder for creating a secret service with custom configuration
///
/// # Example
///
/// ```rust,no_run
/// use swe_secrets::SecretServiceBuilder;
/// use std::time::Duration;
///
/// #[tokio::main]
/// async fn main() -> swe_secrets::SecretsResult<()> {
///     let secrets = SecretServiceBuilder::new()
///         .with_dotenv(".env.local")
///         .with_dotenv(".env")
///         .with_env()
///         .with_env_prefix("APP_")
///         .build()
///         .await?;
///     Ok(())
/// }
/// ```
///
/// ## CRUD Operations
///
/// When using `.with_dotenv()` or `.with_dotenv_create()`, the service
/// supports creating, updating, and deleting secrets:
///
/// ```rust,no_run
/// use swe_secrets::{SecretServiceBuilder, SecretService};
///
/// #[tokio::main]
/// async fn main() -> swe_secrets::SecretsResult<()> {
///     let secrets = SecretServiceBuilder::new()
///         .with_dotenv_create(".env")  // Creates file if not exists
///         .with_env()
///         .build()
///         .await?;
///
///     // Create a new secret
///     secrets.create("NEW_API_KEY", "sk-123").await?;
///
///     // Update existing secret
///     secrets.update("NEW_API_KEY", "sk-456").await?;
///
///     // Delete secret
///     secrets.delete("NEW_API_KEY").await?;
///     Ok(())
/// }
/// ```
pub struct SecretServiceBuilder {
    providers: Vec<Arc<dyn SecretProvider>>,
    config: SecretsConfig,
}

impl SecretServiceBuilder {
    /// Create a new builder
    pub fn new() -> Self {
        Self {
            providers: Vec::new(),
            config: SecretsConfig::default(),
        }
    }

    /// Add environment variable provider
    pub fn with_env(mut self) -> Self {
        self.providers.push(Arc::new(EnvSecretProvider::new()));
        self
    }

    /// Add environment variable provider with a prefix
    pub fn with_env_prefix(mut self, prefix: &str) -> Self {
        self.providers
            .push(Arc::new(EnvSecretProvider::with_prefix(prefix)));
        self
    }

    /// Add .env file provider
    ///
    /// Silently skips if the file doesn't exist.
    #[cfg(feature = "dotenv")]
    pub fn with_dotenv(mut self, path: &str) -> Self {
        if let Ok(provider) = DotEnvProvider::new(path) {
            self.providers.push(Arc::new(provider));
        }
        self
    }

    /// Add .env file provider, creating the file if it doesn't exist
    ///
    /// Use this when you want to enable CRUD operations even if the
    /// .env file doesn't exist yet.
    #[cfg(feature = "dotenv")]
    pub fn with_dotenv_create(mut self, path: &str) -> Self {
        if let Ok(provider) = DotEnvProvider::new_or_create(path) {
            self.providers.push(Arc::new(provider));
        }
        self
    }

    /// Add OS keychain provider for secure local storage
    ///
    /// Stores secrets in the operating system's native credential store:
    /// - macOS: Keychain Services
    /// - Windows: Credential Manager
    /// - Linux: Secret Service (GNOME Keyring, KWallet)
    ///
    /// This is the recommended provider for local development as it provides
    /// actual encryption at rest, unlike .env files.
    #[cfg(feature = "keychain")]
    pub fn with_keychain(mut self) -> Self {
        self.providers.push(Arc::new(KeychainProvider::new()));
        self
    }

    /// Add OS keychain provider with a custom service name
    ///
    /// The service name acts as a namespace for your secrets in the keychain.
    /// Different applications can use different service names to avoid conflicts.
    #[cfg(feature = "keychain")]
    pub fn with_keychain_service(mut self, service: &str) -> Self {
        self.providers
            .push(Arc::new(KeychainProvider::with_service(service)));
        self
    }

    /// Add HashiCorp Vault / OpenBao provider from environment variables
    ///
    /// Requires `VAULT_ADDR` and `VAULT_TOKEN` environment variables.
    /// Works with both HashiCorp Vault and OpenBao (the open-source fork).
    ///
    /// Silently skips if environment variables are not set.
    #[cfg(feature = "vault")]
    pub fn with_vault(mut self) -> Self {
        if let Ok(provider) = VaultProvider::from_env() {
            self.providers.push(Arc::new(provider));
        }
        self
    }

    /// Add HashiCorp Vault / OpenBao provider with explicit configuration
    ///
    /// Use this for programmatic configuration instead of environment variables.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use swe_secrets::SecretServiceBuilder;
    ///
    /// #[tokio::main]
    /// async fn main() -> swe_secrets::SecretsResult<()> {
    ///     let secrets = SecretServiceBuilder::new()
    ///         .with_vault_config("http://vault.example.com:8200", "hvs.XXXXX")
    ///         .with_env()
    ///         .build()
    ///         .await?;
    ///     Ok(())
    /// }
    /// ```
    #[cfg(feature = "vault")]
    pub fn with_vault_config(mut self, address: &str, token: &str) -> Self {
        if let Ok(provider) = VaultProvider::new(address, token) {
            self.providers.push(Arc::new(provider));
        }
        self
    }

    /// Add HashiCorp Vault / OpenBao provider with custom mount and path prefix
    ///
    /// Use this when your secrets are stored in a non-default mount or path.
    #[cfg(feature = "vault")]
    pub fn with_vault_full(
        mut self,
        address: &str,
        token: &str,
        mount: &str,
        path_prefix: &str,
    ) -> Self {
        if let Ok(provider) = VaultProvider::builder()
            .address(address)
            .token(token)
            .mount(mount)
            .path_prefix(path_prefix)
            .build()
        {
            self.providers.push(Arc::new(provider));
        }
        self
    }

    /// Set custom configuration
    pub fn with_config(mut self, config: SecretsConfig) -> Self {
        self.config = config;
        self
    }

    /// Build the secret service
    pub async fn build(self) -> SecretsResult<DefaultSecretService> {
        let service = DefaultSecretService::with_config(self.config);

        for provider in self.providers {
            service.add_provider(provider).await;
        }

        Ok(service)
    }
}

impl Default for SecretServiceBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_from_env() {
        std::env::set_var("TEST_SWE_SECRET", "test_value");

        let secrets = from_env().await.unwrap();
        // Clean API - just pass the key string directly
        let secret = secrets.get("TEST_SWE_SECRET").await;
        assert!(secret.is_ok());
        assert_eq!(secret.unwrap().value.expose(), "test_value");

        std::env::remove_var("TEST_SWE_SECRET");
    }

    #[tokio::test]
    async fn test_builder() {
        std::env::set_var("TEST_BUILDER_SECRET", "builder_value");

        let secrets = SecretServiceBuilder::new()
            .with_env()
            .build()
            .await
            .unwrap();

        let secret = secrets.get("TEST_BUILDER_SECRET").await;
        assert!(secret.is_ok());

        std::env::remove_var("TEST_BUILDER_SECRET");
    }

    #[test]
    fn test_secret_key_name() {
        assert_eq!(SecretKey::new("OPENAI_API_KEY").name(), "OPENAI_API_KEY");
        assert_eq!(SecretKey::new("CUSTOM_KEY").name(), "CUSTOM_KEY");
    }

    #[test]
    fn test_secret_value_debug() {
        let value = SecretValue::new("super_secret");
        let debug_str = format!("{:?}", value);
        assert!(!debug_str.contains("super_secret"));
        assert!(debug_str.contains("***"));
    }
}
