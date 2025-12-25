//! API layer for secrets management
//!
//! This crate defines the async `SecretService` trait that consumers use
//! to access secrets. The API is generic - consumers define their own
//! key constants.
//!
//! # Example
//!
//! ```rust,no_run
//! use secrets_api::SecretService;
//!
//! // Define your module's keys
//! pub mod keys {
//!     pub const API_KEY: &str = "MY_API_KEY";
//!     pub const DATABASE_URL: &str = "DATABASE_URL";
//! }
//!
//! async fn get_api_key(service: &impl SecretService) -> Result<String, Box<dyn std::error::Error>> {
//!     // Just pass the key constant directly
//!     let secret = service.get(keys::API_KEY).await?;
//!     Ok(secret.value.expose().to_string())
//! }
//! ```

mod service;

// Re-export SPI types (models, errors, traits)
pub use secrets_spi::{
    CrudOperation, Secret, SecretKey, SecretSource, SecretValue, SecretWriteResult, SecretsConfig,
    SecretsError, SecretsResult,
};

// Export the service trait
pub use service::SecretService;
