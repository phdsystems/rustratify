/// Integration tests for DefaultEmbeddingService
///
/// These tests verify the embedding service layer functionality.

use embedding_common::{EmbeddingModel, EmbeddingConfig};
use embedding_core::{DefaultEmbeddingService, OpenAiEmbeddingProvider};
use embedding_api::EmbeddingService;

// =============================================================================
// Service Creation Tests
// =============================================================================

#[test]
fn test_service_creation() {
    let provider = OpenAiEmbeddingProvider::new("test-key".to_string());
    let _service = DefaultEmbeddingService::new(provider);
    // Service created successfully
}

#[test]
fn test_service_with_unconfigured_provider() {
    let provider = OpenAiEmbeddingProvider::new("".to_string());
    let _service = DefaultEmbeddingService::new(provider);
    // Service should be created even with unconfigured provider
}

// =============================================================================
// Dimension Tests
// =============================================================================

#[test]
fn test_service_dimension_openai() {
    let provider = OpenAiEmbeddingProvider::new("test-key".to_string());
    let service = DefaultEmbeddingService::new(provider);
    assert_eq!(service.dimension(), 1536);
}

// =============================================================================
// EmbeddingConfig Tests
// =============================================================================

#[test]
fn test_embedding_config_new() {
    let config = EmbeddingConfig::new(EmbeddingModel::TextEmbedding3Small);
    assert!(matches!(config.model, EmbeddingModel::TextEmbedding3Small));
    assert!(config.dimensions.is_none());
    assert!(config.api_key.is_none());
    assert!(config.base_url.is_none());
    assert!(config.timeout_ms.is_none());
}

#[test]
fn test_embedding_config_builder() {
    let config = EmbeddingConfig::new(EmbeddingModel::TextEmbedding3Large)
        .with_dimensions(1024)
        .with_api_key("my-key")
        .with_base_url("https://custom.api.com")
        .with_timeout_ms(30000);

    assert!(matches!(config.model, EmbeddingModel::TextEmbedding3Large));
    assert_eq!(config.dimensions, Some(1024));
    assert_eq!(config.api_key, Some("my-key".to_string()));
    assert_eq!(config.base_url, Some("https://custom.api.com".to_string()));
    assert_eq!(config.timeout_ms, Some(30000));
}

// =============================================================================
// EmbeddingModel Tests
// =============================================================================

#[test]
fn test_embedding_model_as_str() {
    assert_eq!(EmbeddingModel::TextEmbedding3Small.as_str(), "text-embedding-3-small");
    assert_eq!(EmbeddingModel::TextEmbedding3Large.as_str(), "text-embedding-3-large");
    assert_eq!(EmbeddingModel::TextEmbeddingAda002.as_str(), "text-embedding-ada-002");
    assert_eq!(EmbeddingModel::VoyageCode2.as_str(), "voyage-code-2");
    assert_eq!(EmbeddingModel::VoyageLarge2.as_str(), "voyage-large-2");
    assert_eq!(EmbeddingModel::CohereEmbedEnglishV3.as_str(), "embed-english-v3.0");
}

#[test]
fn test_embedding_model_custom() {
    let custom = EmbeddingModel::Custom("my-custom-model".to_string());
    assert_eq!(custom.as_str(), "my-custom-model");
}

#[test]
fn test_embedding_model_equality() {
    assert_eq!(EmbeddingModel::TextEmbedding3Small, EmbeddingModel::TextEmbedding3Small);
    assert_ne!(EmbeddingModel::TextEmbedding3Small, EmbeddingModel::TextEmbedding3Large);

    let custom1 = EmbeddingModel::Custom("model".to_string());
    let custom2 = EmbeddingModel::Custom("model".to_string());
    assert_eq!(custom1, custom2);

    let custom3 = EmbeddingModel::Custom("other".to_string());
    assert_ne!(custom1, custom3);
}

// =============================================================================
// Serialization Tests
// =============================================================================

#[test]
fn test_embedding_model_serialization() {
    let model = EmbeddingModel::TextEmbedding3Small;
    let json = serde_json::to_string(&model).expect("Should serialize");
    assert!(json.contains("text-embedding-3-small"));

    let deserialized: EmbeddingModel = serde_json::from_str(&json).expect("Should deserialize");
    assert_eq!(deserialized, model);
}

#[test]
fn test_embedding_config_serialization() {
    let config = EmbeddingConfig::new(EmbeddingModel::VoyageCode2)
        .with_dimensions(512)
        .with_timeout_ms(5000);

    let json = serde_json::to_string(&config).expect("Should serialize");
    let deserialized: EmbeddingConfig = serde_json::from_str(&json).expect("Should deserialize");

    assert!(matches!(deserialized.model, EmbeddingModel::VoyageCode2));
    assert_eq!(deserialized.dimensions, Some(512));
    assert_eq!(deserialized.timeout_ms, Some(5000));
}
