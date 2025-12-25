/// Integration tests for embedding providers
///
/// These tests verify provider configuration and basic functionality
/// without making actual API calls.

use embedding_core::{CohereEmbeddingProvider, OpenAiEmbeddingProvider, VoyageEmbeddingProvider};
use embedding_spi::EmbeddingProvider;

// =============================================================================
// OpenAI Embedding Provider Tests
// =============================================================================

#[test]
fn test_openai_provider_name() {
    let provider = OpenAiEmbeddingProvider::new("test-key".to_string());
    assert_eq!(provider.name(), "openai");
}

#[test]
fn test_openai_provider_dimension() {
    let provider = OpenAiEmbeddingProvider::new("test-key".to_string());
    // Default dimension for text-embedding-3-small is 1536
    assert_eq!(provider.dimension(), 1536);
}

#[test]
fn test_openai_provider_models() {
    let provider = OpenAiEmbeddingProvider::new("test-key".to_string());
    let models = provider.models();
    assert!(models.contains(&"text-embedding-3-small"));
    assert!(models.contains(&"text-embedding-3-large"));
    assert!(models.contains(&"text-embedding-ada-002"));
}

#[test]
fn test_openai_provider_is_configured() {
    let provider = OpenAiEmbeddingProvider::new("test-key".to_string());
    assert!(provider.is_configured());

    let empty_provider = OpenAiEmbeddingProvider::new("".to_string());
    assert!(!empty_provider.is_configured());
}

#[test]
fn test_openai_from_env_without_key() {
    let saved = std::env::var("OPENAI_API_KEY").ok();
    std::env::remove_var("OPENAI_API_KEY");

    let result = OpenAiEmbeddingProvider::from_env();
    assert!(result.is_err());

    if let Some(key) = saved {
        std::env::set_var("OPENAI_API_KEY", key);
    }
}

#[test]
fn test_openai_provider_large_model_dimension() {
    let saved = std::env::var("OPENAI_API_KEY").ok();
    std::env::set_var("OPENAI_API_KEY", "test-key");

    let provider = OpenAiEmbeddingProvider::from_env_with_model("text-embedding-3-large")
        .expect("Should create provider");
    assert_eq!(provider.dimension(), 3072);

    if let Some(key) = saved {
        std::env::set_var("OPENAI_API_KEY", key);
    } else {
        std::env::remove_var("OPENAI_API_KEY");
    }
}

// =============================================================================
// Voyage Embedding Provider Tests
// =============================================================================

#[test]
fn test_voyage_provider_name() {
    let provider = VoyageEmbeddingProvider::new("test-key".to_string());
    assert_eq!(provider.name(), "voyage");
}

#[test]
fn test_voyage_provider_dimension() {
    let provider = VoyageEmbeddingProvider::new("test-key".to_string());
    assert_eq!(provider.dimension(), 1024);
}

#[test]
fn test_voyage_provider_models() {
    let provider = VoyageEmbeddingProvider::new("test-key".to_string());
    let models = provider.models();
    assert!(models.contains(&"voyage-code-2"));
    assert!(models.contains(&"voyage-large-2"));
    assert!(models.contains(&"voyage-2"));
}

#[test]
fn test_voyage_provider_is_configured() {
    let provider = VoyageEmbeddingProvider::new("test-key".to_string());
    assert!(provider.is_configured());

    let empty_provider = VoyageEmbeddingProvider::new("".to_string());
    assert!(!empty_provider.is_configured());
}

#[test]
fn test_voyage_from_env_without_key() {
    let saved = std::env::var("VOYAGE_API_KEY").ok();
    std::env::remove_var("VOYAGE_API_KEY");

    let result = VoyageEmbeddingProvider::from_env();
    assert!(result.is_err());

    if let Some(key) = saved {
        std::env::set_var("VOYAGE_API_KEY", key);
    }
}

#[test]
fn test_voyage_code_model_dimension() {
    let saved = std::env::var("VOYAGE_API_KEY").ok();
    std::env::set_var("VOYAGE_API_KEY", "test-key");

    let provider = VoyageEmbeddingProvider::from_env_with_model("voyage-code-2")
        .expect("Should create provider");
    assert_eq!(provider.dimension(), 1536);

    if let Some(key) = saved {
        std::env::set_var("VOYAGE_API_KEY", key);
    } else {
        std::env::remove_var("VOYAGE_API_KEY");
    }
}

// =============================================================================
// Cohere Embedding Provider Tests
// =============================================================================

#[test]
fn test_cohere_provider_name() {
    let provider = CohereEmbeddingProvider::new("test-key".to_string());
    assert_eq!(provider.name(), "cohere");
}

#[test]
fn test_cohere_provider_dimension() {
    let provider = CohereEmbeddingProvider::new("test-key".to_string());
    assert_eq!(provider.dimension(), 1024);
}

#[test]
fn test_cohere_provider_models() {
    let provider = CohereEmbeddingProvider::new("test-key".to_string());
    let models = provider.models();
    assert!(models.contains(&"embed-english-v3.0"));
    assert!(models.contains(&"embed-multilingual-v3.0"));
}

#[test]
fn test_cohere_provider_is_configured() {
    let provider = CohereEmbeddingProvider::new("test-key".to_string());
    assert!(provider.is_configured());

    let empty_provider = CohereEmbeddingProvider::new("".to_string());
    assert!(!empty_provider.is_configured());
}

#[test]
fn test_cohere_from_env_without_key() {
    let saved = std::env::var("COHERE_API_KEY").ok();
    std::env::remove_var("COHERE_API_KEY");

    let result = CohereEmbeddingProvider::from_env();
    assert!(result.is_err());

    if let Some(key) = saved {
        std::env::set_var("COHERE_API_KEY", key);
    }
}

// =============================================================================
// Cross-Provider Tests
// =============================================================================

#[test]
fn test_all_providers_have_unique_names() {
    let openai = OpenAiEmbeddingProvider::new("key".to_string());
    let voyage = VoyageEmbeddingProvider::new("key".to_string());
    let cohere = CohereEmbeddingProvider::new("key".to_string());

    let names = vec![openai.name(), voyage.name(), cohere.name()];
    let unique_names: std::collections::HashSet<_> = names.iter().collect();

    assert_eq!(names.len(), unique_names.len(), "All providers should have unique names");
}

#[test]
fn test_all_providers_have_positive_dimensions() {
    let openai = OpenAiEmbeddingProvider::new("key".to_string());
    let voyage = VoyageEmbeddingProvider::new("key".to_string());
    let cohere = CohereEmbeddingProvider::new("key".to_string());

    assert!(openai.dimension() > 0);
    assert!(voyage.dimension() > 0);
    assert!(cohere.dimension() > 0);
}

#[test]
fn test_all_providers_have_models() {
    let openai = OpenAiEmbeddingProvider::new("key".to_string());
    let voyage = VoyageEmbeddingProvider::new("key".to_string());
    let cohere = CohereEmbeddingProvider::new("key".to_string());

    assert!(!openai.models().is_empty());
    assert!(!voyage.models().is_empty());
    assert!(!cohere.models().is_empty());
}
