pub mod error;
pub mod keys;
pub mod provider_config;
pub mod types;

pub use error::{EmbeddingError, EmbeddingResult};
pub use provider_config::{EmbeddingAppConfig, EmbeddingProviderConfig, ProviderSpec, ProvidersConfig};
pub use types::{
    Embedding, EmbeddingConfig, EmbeddingModel, EmbeddingRequest, EmbeddingResponse,
    EmbeddingUsage,
};

// Keys module is accessed as `embedding_common::keys::OPENAI_API_KEY`
// Provider IDs are accessed as `embedding_common::provider_config::provider_id::OPENAI`
