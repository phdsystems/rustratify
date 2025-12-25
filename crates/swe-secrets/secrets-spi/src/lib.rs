//! Service Provider Interface for secrets
//!
//! This crate defines the `SecretProvider` trait that must be implemented
//! by all secret provider backends, along with core types and errors.

mod errors;
mod models;
mod traits;

// Export all types from models
pub use models::{
    CrudOperation, Secret, SecretKey, SecretSource, SecretValue, SecretWriteResult, SecretsConfig,
};

// Export all error types
pub use errors::{SecretsError, SecretsResult};

// Export the provider traits
pub use traits::{SecretProvider, WritableSecretProvider};
