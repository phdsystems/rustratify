//! Service Provider Interface for secrets
//!
//! This crate defines the `SecretProvider` trait that must be implemented
//! by all secret provider backends.

mod provider;

// Re-export common types
pub use secrets_common::{
    CrudOperation, Secret, SecretKey, SecretSource, SecretValue, SecretWriteResult, SecretsError,
    SecretsResult,
};

// Export the provider traits
pub use provider::{SecretProvider, WritableSecretProvider};
