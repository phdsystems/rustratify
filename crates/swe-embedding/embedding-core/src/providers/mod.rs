mod openai;
mod voyage;
mod cohere;

#[cfg(feature = "openai")]
pub use openai::OpenAiEmbeddingProvider;

#[cfg(feature = "voyage")]
pub use voyage::VoyageEmbeddingProvider;

#[cfg(feature = "cohere")]
pub use cohere::CohereEmbeddingProvider;
