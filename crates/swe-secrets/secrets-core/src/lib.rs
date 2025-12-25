//! Core implementations for the secrets module
//!
//! This crate provides concrete implementations of the secret provider
//! and service traits.

pub mod providers;
mod service;

// Re-export common types
pub use secrets_common::{
    CrudOperation, Secret, SecretKey, SecretSource, SecretValue, SecretWriteResult, SecretsConfig,
    SecretsError, SecretsResult,
};

// Re-export traits
pub use secrets_api::SecretService;
pub use secrets_spi::{SecretProvider, WritableSecretProvider};

// Export implementations
pub use providers::EnvSecretProvider;

#[cfg(feature = "dotenv")]
pub use providers::DotEnvProvider;

#[cfg(feature = "dotenv")]
pub use providers::EnvFile;

#[cfg(feature = "keychain")]
pub use providers::KeychainProvider;

#[cfg(feature = "vault")]
pub use providers::{VaultProvider, VaultProviderBuilder};

pub use service::DefaultSecretService;
