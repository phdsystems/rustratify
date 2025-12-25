//! E2E tests for Cohere embedding provider
//!
//! These tests make actual API calls to Cohere.
//! Requires COHERE_API_KEY environment variable.

use embedding_core::CohereEmbeddingProvider;
use embedding_spi::EmbeddingProvider;

/// Check if Cohere API key is available
fn has_cohere_key() -> bool {
    std::env::var("COHERE_API_KEY").is_ok()
}

// =============================================================================
// Basic Embedding Tests
// =============================================================================

#[tokio::test]
async fn test_cohere_embed_single_text() {
    if !has_cohere_key() {
        eprintln!("Skipping test: COHERE_API_KEY not set");
        return;
    }

    let provider = CohereEmbeddingProvider::from_env().expect("Failed to create provider");

    let embedding = provider.embed("Hello, world!").await;
    assert!(embedding.is_ok(), "Should embed successfully: {:?}", embedding.err());

    let embedding = embedding.unwrap();
    assert_eq!(embedding.len(), provider.dimension(), "Embedding should match provider dimension");
}

#[tokio::test]
async fn test_cohere_embed_batch() {
    if !has_cohere_key() {
        eprintln!("Skipping test: COHERE_API_KEY not set");
        return;
    }

    let provider = CohereEmbeddingProvider::from_env().expect("Failed to create provider");

    let texts = vec!["First text", "Second text", "Third text"];
    let embeddings = provider.embed_batch(&texts).await;
    assert!(embeddings.is_ok(), "Should embed batch successfully");

    let embeddings = embeddings.unwrap();
    assert_eq!(embeddings.len(), 3, "Should have 3 embeddings");

    for embedding in &embeddings {
        assert_eq!(embedding.len(), provider.dimension());
    }
}

#[tokio::test]
async fn test_cohere_embed_empty_batch() {
    if !has_cohere_key() {
        eprintln!("Skipping test: COHERE_API_KEY not set");
        return;
    }

    let provider = CohereEmbeddingProvider::from_env().expect("Failed to create provider");

    let texts: Vec<&str> = vec![];
    let embeddings = provider.embed_batch(&texts).await;
    assert!(embeddings.is_ok(), "Empty batch should succeed");

    let embeddings = embeddings.unwrap();
    assert!(embeddings.is_empty(), "Should return empty vector");
}

// =============================================================================
// Similarity Tests
// =============================================================================

#[tokio::test]
async fn test_cohere_similar_texts_have_similar_embeddings() {
    if !has_cohere_key() {
        eprintln!("Skipping test: COHERE_API_KEY not set");
        return;
    }

    let provider = CohereEmbeddingProvider::from_env().expect("Failed to create provider");

    let text1 = "Dogs are loyal pets";
    let text2 = "Canines make faithful companions";
    let text3 = "The stock market crashed yesterday";

    let emb1 = provider.embed(text1).await.expect("Should embed");
    let emb2 = provider.embed(text2).await.expect("Should embed");
    let emb3 = provider.embed(text3).await.expect("Should embed");

    fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
        let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
        dot / (norm_a * norm_b)
    }

    let sim_12 = cosine_similarity(&emb1, &emb2);
    let sim_13 = cosine_similarity(&emb1, &emb3);

    assert!(
        sim_12 > sim_13,
        "Similar texts should have higher similarity: {} vs {}",
        sim_12,
        sim_13
    );
}

// =============================================================================
// Usage Tracking Tests
// =============================================================================

#[tokio::test]
async fn test_cohere_embed_with_usage() {
    if !has_cohere_key() {
        eprintln!("Skipping test: COHERE_API_KEY not set");
        return;
    }

    let provider = CohereEmbeddingProvider::from_env().expect("Failed to create provider");

    let response = provider.embed_with_usage("Hello, world!").await;
    assert!(response.is_ok(), "Should embed with usage");

    let response = response.unwrap();
    assert_eq!(response.embeddings.len(), 1);
    assert!(response.usage.prompt_tokens > 0, "Should have prompt tokens");
}

// =============================================================================
// Error Handling Tests
// =============================================================================

#[tokio::test]
async fn test_cohere_invalid_api_key() {
    let provider = CohereEmbeddingProvider::new("invalid-key".to_string());

    let result = provider.embed("Hello").await;
    assert!(result.is_err(), "Should fail with invalid API key");
}

// =============================================================================
// Model Selection Tests
// =============================================================================

#[tokio::test]
async fn test_cohere_english_model() {
    if !has_cohere_key() {
        eprintln!("Skipping test: COHERE_API_KEY not set");
        return;
    }

    let provider = CohereEmbeddingProvider::from_env_with_model("embed-english-v3.0")
        .expect("Failed to create provider");

    let embedding = provider.embed("Test text").await;
    assert!(embedding.is_ok(), "Should work with embed-english-v3.0");
    assert_eq!(embedding.unwrap().len(), 1024);
}

#[tokio::test]
async fn test_cohere_multilingual_model() {
    if !has_cohere_key() {
        eprintln!("Skipping test: COHERE_API_KEY not set");
        return;
    }

    let provider = CohereEmbeddingProvider::from_env_with_model("embed-multilingual-v3.0")
        .expect("Failed to create provider");

    let embedding = provider.embed("Bonjour le monde").await;
    assert!(embedding.is_ok(), "Should work with embed-multilingual-v3.0");
    assert_eq!(embedding.unwrap().len(), 1024);
}
