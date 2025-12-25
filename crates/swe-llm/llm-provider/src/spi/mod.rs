//! LLM SPI - Service Provider Interface for LLM backends
//!
//! This module contains all the types, errors, traits, and configurations
//! needed for implementing and using LLM providers.

pub mod config;
pub mod errors;
pub mod keys;
pub mod models;
pub mod provider_config;
pub mod traits;

// Re-export everything from submodules
pub use config::*;
pub use errors::*;
pub use models::*;
pub use provider_config::{AppLlmConfig, LlmConfig, ProviderSpec, ProvidersConfig};
pub use traits::*;

// Keys module is accessed as `llm_provider::spi::keys::OPENAI_API_KEY`
// rather than re-exported to keep namespace clean
