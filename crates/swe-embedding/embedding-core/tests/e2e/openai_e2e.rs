//! E2E tests for OpenAI embedding provider
//!
//! These tests make actual API calls to OpenAI.
//! Requires OPENAI_API_KEY environment variable.

use embedding_core::OpenAiEmbeddingProvider;
use embedding_spi::EmbeddingProvider;

/// Check if OpenAI API key is available
fn has_openai_key() -> bool {
    std::env::var("OPENAI_API_KEY").is_ok()
}

// =============================================================================
// Basic Embedding Tests
// =============================================================================

#[tokio::test]
async fn test_openai_embed_single_text() {
    if !has_openai_key() {
        eprintln!("Skipping test: OPENAI_API_KEY not set");
        return;
    }

    let provider = OpenAiEmbeddingProvider::from_env().expect("Failed to create provider");

    let embedding = provider.embed("Hello, world!").await;
    assert!(embedding.is_ok(), "Should embed successfully: {:?}", embedding.err());

    let embedding = embedding.unwrap();
    assert_eq!(embedding.len(), provider.dimension(), "Embedding should match provider dimension");

    // Verify embedding is normalized (L2 norm close to 1)
    let norm: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
    assert!((norm - 1.0).abs() < 0.1, "Embedding should be approximately normalized");
}

#[tokio::test]
async fn test_openai_embed_batch() {
    if !has_openai_key() {
        eprintln!("Skipping test: OPENAI_API_KEY not set");
        return;
    }

    let provider = OpenAiEmbeddingProvider::from_env().expect("Failed to create provider");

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
async fn test_openai_embed_empty_batch() {
    if !has_openai_key() {
        eprintln!("Skipping test: OPENAI_API_KEY not set");
        return;
    }

    let provider = OpenAiEmbeddingProvider::from_env().expect("Failed to create provider");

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
async fn test_openai_similar_texts_have_similar_embeddings() {
    if !has_openai_key() {
        eprintln!("Skipping test: OPENAI_API_KEY not set");
        return;
    }

    let provider = OpenAiEmbeddingProvider::from_env().expect("Failed to create provider");

    let text1 = "The cat sat on the mat";
    let text2 = "A cat was sitting on a mat";
    let text3 = "Python is a programming language";

    let emb1 = provider.embed(text1).await.expect("Should embed");
    let emb2 = provider.embed(text2).await.expect("Should embed");
    let emb3 = provider.embed(text3).await.expect("Should embed");

    // Calculate cosine similarity
    fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
        let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
        dot / (norm_a * norm_b)
    }

    let sim_12 = cosine_similarity(&emb1, &emb2);
    let sim_13 = cosine_similarity(&emb1, &emb3);

    // Similar texts should have higher similarity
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
async fn test_openai_embed_with_usage() {
    if !has_openai_key() {
        eprintln!("Skipping test: OPENAI_API_KEY not set");
        return;
    }

    let provider = OpenAiEmbeddingProvider::from_env().expect("Failed to create provider");

    let response = provider.embed_with_usage("Hello, world!").await;
    assert!(response.is_ok(), "Should embed with usage");

    let response = response.unwrap();
    assert_eq!(response.embeddings.len(), 1);
    assert!(response.usage.prompt_tokens > 0, "Should have prompt tokens");
    assert!(response.usage.total_tokens > 0, "Should have total tokens");
}

// =============================================================================
// Error Handling Tests
// =============================================================================

#[tokio::test]
async fn test_openai_invalid_api_key() {
    let provider = OpenAiEmbeddingProvider::new("invalid-key".to_string());

    let result = provider.embed("Hello").await;
    assert!(result.is_err(), "Should fail with invalid API key");
}

// =============================================================================
// Model Selection Tests
// =============================================================================

#[tokio::test]
async fn test_openai_text_embedding_3_small() {
    if !has_openai_key() {
        eprintln!("Skipping test: OPENAI_API_KEY not set");
        return;
    }

    let provider = OpenAiEmbeddingProvider::from_env_with_model("text-embedding-3-small")
        .expect("Failed to create provider");

    let embedding = provider.embed("Test text").await;
    assert!(embedding.is_ok(), "Should work with text-embedding-3-small");
    assert_eq!(embedding.unwrap().len(), 1536);
}

#[tokio::test]
async fn test_openai_text_embedding_3_large() {
    if !has_openai_key() {
        eprintln!("Skipping test: OPENAI_API_KEY not set");
        return;
    }

    let provider = OpenAiEmbeddingProvider::from_env_with_model("text-embedding-3-large")
        .expect("Failed to create provider");

    let embedding = provider.embed("Test text").await;
    assert!(embedding.is_ok(), "Should work with text-embedding-3-large");
    assert_eq!(embedding.unwrap().len(), 3072);
}
