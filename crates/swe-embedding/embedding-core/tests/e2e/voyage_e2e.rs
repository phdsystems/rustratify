//! E2E tests for Voyage embedding provider
//!
//! These tests make actual API calls to Voyage AI.
//! Requires VOYAGE_API_KEY environment variable.

use embedding_core::VoyageEmbeddingProvider;
use embedding_spi::EmbeddingProvider;

/// Check if Voyage API key is available
fn has_voyage_key() -> bool {
    std::env::var("VOYAGE_API_KEY").is_ok()
}

// =============================================================================
// Basic Embedding Tests
// =============================================================================

#[tokio::test]
async fn test_voyage_embed_single_text() {
    if !has_voyage_key() {
        eprintln!("Skipping test: VOYAGE_API_KEY not set");
        return;
    }

    let provider = VoyageEmbeddingProvider::from_env().expect("Failed to create provider");

    let embedding = provider.embed("Hello, world!").await;
    assert!(embedding.is_ok(), "Should embed successfully: {:?}", embedding.err());

    let embedding = embedding.unwrap();
    assert_eq!(embedding.len(), provider.dimension(), "Embedding should match provider dimension");
}

#[tokio::test]
async fn test_voyage_embed_batch() {
    if !has_voyage_key() {
        eprintln!("Skipping test: VOYAGE_API_KEY not set");
        return;
    }

    let provider = VoyageEmbeddingProvider::from_env().expect("Failed to create provider");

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
async fn test_voyage_embed_empty_batch() {
    if !has_voyage_key() {
        eprintln!("Skipping test: VOYAGE_API_KEY not set");
        return;
    }

    let provider = VoyageEmbeddingProvider::from_env().expect("Failed to create provider");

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
async fn test_voyage_similar_texts_have_similar_embeddings() {
    if !has_voyage_key() {
        eprintln!("Skipping test: VOYAGE_API_KEY not set");
        return;
    }

    let provider = VoyageEmbeddingProvider::from_env().expect("Failed to create provider");

    let text1 = "Machine learning is a subset of artificial intelligence";
    let text2 = "AI includes machine learning as a subfield";
    let text3 = "The weather is sunny today";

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
// Error Handling Tests
// =============================================================================

#[tokio::test]
async fn test_voyage_invalid_api_key() {
    let provider = VoyageEmbeddingProvider::new("invalid-key".to_string());

    let result = provider.embed("Hello").await;
    assert!(result.is_err(), "Should fail with invalid API key");
}

// =============================================================================
// Model Selection Tests
// =============================================================================

#[tokio::test]
async fn test_voyage_code_model() {
    if !has_voyage_key() {
        eprintln!("Skipping test: VOYAGE_API_KEY not set");
        return;
    }

    let provider = VoyageEmbeddingProvider::from_env_with_model("voyage-code-2")
        .expect("Failed to create provider");

    let code = "fn main() { println!(\"Hello\"); }";
    let embedding = provider.embed(code).await;
    assert!(embedding.is_ok(), "Should work with voyage-code-2");
    assert_eq!(embedding.unwrap().len(), 1536);
}

#[tokio::test]
async fn test_voyage_default_model() {
    if !has_voyage_key() {
        eprintln!("Skipping test: VOYAGE_API_KEY not set");
        return;
    }

    let provider = VoyageEmbeddingProvider::from_env().expect("Failed to create provider");

    let embedding = provider.embed("Test text").await;
    assert!(embedding.is_ok(), "Should work with default model");
    assert_eq!(embedding.unwrap().len(), provider.dimension());
}
