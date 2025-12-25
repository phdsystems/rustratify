//! E2E tests for Gemini provider
//!
//! These tests make actual API calls to Google Gemini.
//! Requires GEMINI_API_KEY environment variable.

use llm_provider::{
    CompletionRequest, Message, MessageContent, ProviderConfig, Role,
    GeminiProvider, AsyncLlmProvider,
};

/// Helper function to create a message
fn create_message(role: Role, content: &str) -> Message {
    Message {
        role,
        content: MessageContent::Text(content.to_string()),
        name: None,
        tool_call_id: None,
    }
}

/// Check if Gemini API key is available
fn has_gemini_key() -> bool {
    std::env::var("GEMINI_API_KEY").is_ok()
}

// =============================================================================
// Basic Completion Tests
// =============================================================================

#[tokio::test]
async fn test_gemini_simple_completion() {
    if !has_gemini_key() {
        eprintln!("Skipping test: GEMINI_API_KEY not set");
        return;
    }

    let provider = GeminiProvider::from_env().expect("Failed to create provider");

    let request = CompletionRequest {
        model: "gemini-1.5-flash".to_string(),
        messages: vec![create_message(Role::User, "Say 'hello' and nothing else.")],
        temperature: Some(0.0),
        max_tokens: Some(10),
        top_p: None,
        stop: None,
        tools: None,
        tool_choice: None,
    };

    let response = provider.complete(&request).await;
    assert!(response.is_ok(), "Should complete successfully: {:?}", response.err());

    let response = response.unwrap();
    let content = response.content.unwrap_or_default();
    assert!(!content.is_empty(), "Response should have content");
}

#[tokio::test]
async fn test_gemini_conversation_context() {
    if !has_gemini_key() {
        eprintln!("Skipping test: GEMINI_API_KEY not set");
        return;
    }

    let provider = GeminiProvider::from_env().expect("Failed to create provider");

    let request = CompletionRequest {
        model: "gemini-1.5-flash".to_string(),
        messages: vec![
            create_message(Role::User, "Remember: the secret word is 'banana'."),
            create_message(Role::Assistant, "I will remember that the secret word is 'banana'."),
            create_message(Role::User, "What is the secret word?"),
        ],
        temperature: Some(0.0),
        max_tokens: Some(50),
        top_p: None,
        stop: None,
        tools: None,
        tool_choice: None,
    };

    let response = provider.complete(&request).await;
    assert!(response.is_ok(), "Should complete successfully");

    let response = response.unwrap();
    let content = response.content.unwrap_or_default();
    assert!(
        content.to_lowercase().contains("banana"),
        "Response should remember the secret word"
    );
}

// =============================================================================
// Error Handling Tests
// =============================================================================

#[tokio::test]
async fn test_gemini_invalid_api_key() {
    let provider = GeminiProvider::new(ProviderConfig {
        name: "gemini".to_string(),
        api_key: Some("invalid-key".to_string()),
        base_url: None,
        timeout_ms: 30_000,
        max_retries: 0,
        extra: Default::default(),
    });

    let request = CompletionRequest {
        model: "gemini-1.5-flash".to_string(),
        messages: vec![create_message(Role::User, "Hello")],
        temperature: None,
        max_tokens: Some(10),
        top_p: None,
        stop: None,
        tools: None,
        tool_choice: None,
    };

    let response = provider.complete(&request).await;
    assert!(response.is_err(), "Should fail with invalid API key");
}

#[tokio::test]
async fn test_gemini_invalid_model() {
    if !has_gemini_key() {
        eprintln!("Skipping test: GEMINI_API_KEY not set");
        return;
    }

    let provider = GeminiProvider::from_env().expect("Failed to create provider");

    let request = CompletionRequest {
        model: "nonexistent-gemini-model".to_string(),
        messages: vec![create_message(Role::User, "Hello")],
        temperature: None,
        max_tokens: Some(10),
        top_p: None,
        stop: None,
        tools: None,
        tool_choice: None,
    };

    let response = provider.complete(&request).await;
    assert!(response.is_err(), "Should fail with invalid model");
}

// =============================================================================
// Model Selection Tests
// =============================================================================

#[tokio::test]
async fn test_gemini_flash_model() {
    if !has_gemini_key() {
        eprintln!("Skipping test: GEMINI_API_KEY not set");
        return;
    }

    let provider = GeminiProvider::from_env()
        .expect("Failed to create provider");

    let request = CompletionRequest {
        model: "gemini-1.5-flash".to_string(),
        messages: vec![create_message(Role::User, "What is 5+5? Answer with just the number.")],
        temperature: Some(0.0),
        max_tokens: Some(10),
        top_p: None,
        stop: None,
        tools: None,
        tool_choice: None,
    };

    let response = provider.complete(&request).await;
    assert!(response.is_ok(), "Flash model should work");

    let response = response.unwrap();
    let content = response.content.unwrap_or_default();
    assert!(content.contains("10"), "Should return correct answer");
}

#[tokio::test]
async fn test_gemini_pro_model() {
    if !has_gemini_key() {
        eprintln!("Skipping test: GEMINI_API_KEY not set");
        return;
    }

    let provider = GeminiProvider::from_env()
        .expect("Failed to create provider");

    let request = CompletionRequest {
        model: "gemini-1.5-pro".to_string(),
        messages: vec![create_message(Role::User, "What is 3*3? Answer with just the number.")],
        temperature: Some(0.0),
        max_tokens: Some(10),
        top_p: None,
        stop: None,
        tools: None,
        tool_choice: None,
    };

    let response = provider.complete(&request).await;
    assert!(response.is_ok(), "Pro model should work");

    let response = response.unwrap();
    let content = response.content.unwrap_or_default();
    assert!(content.contains("9"), "Should return correct answer");
}
