//! Common types and errors for the swe-secrets crate
//!
//! This crate provides shared types used across all layers of the secrets module.

mod error;
mod types;

pub use error::{SecretsError, SecretsResult};
pub use types::{
    CrudOperation, Secret, SecretKey, SecretSource, SecretValue, SecretWriteResult, SecretsConfig,
};
