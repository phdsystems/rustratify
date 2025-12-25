//! Service Provider Interface for secrets
//!
//! This crate defines the `SecretProvider` trait that must be implemented
//! by all secret provider backends, along with core types and errors.
//!
//! # Macros
//!
//! This crate provides helper macros to reduce boilerplate in provider implementations:
//!
//! - [`block_on_async!`] - Bridge async code to sync context using tokio's block_in_place
//! - [`acquire_read_lock!`] - Acquire a read lock with proper error handling
//! - [`acquire_write_lock!`] - Acquire a write lock with proper error handling
//! - [`impl_key_tracking!`] - Implement key tracking for providers
//!
//! ```ignore
//! use secrets_spi::{block_on_async, acquire_read_lock, acquire_write_lock, SecretsResult};
//! use std::sync::RwLock;
//!
//! fn example(lock: &RwLock<String>) -> SecretsResult<()> {
//!     let guard = acquire_read_lock!(lock);
//!     // Use guard...
//!     Ok(())
//! }
//!
//! // Bridge async to sync
//! fn get_data() -> String {
//!     block_on_async!(async_fetch_data())
//! }
//! ```

mod errors;
#[macro_use]
mod macros;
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
