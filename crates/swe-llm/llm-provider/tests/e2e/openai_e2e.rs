//! E2E tests for OpenAI provider
//!
//! These tests make actual API calls to OpenAI.
//! Requires OPENAI_API_KEY environment variable.

use llm_provider::{
    CompletionRequest, Message, MessageContent, ProviderConfig, Role,
    OpenAiProvider, AsyncLlmProvider,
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

/// Check if OpenAI API key is available
fn has_openai_key() -> bool {
    std::env::var("OPENAI_API_KEY").is_ok()
}

// =============================================================================
// Basic Completion Tests
// =============================================================================

#[tokio::test]
async fn test_openai_simple_completion() {
    if !has_openai_key() {
        eprintln!("Skipping test: OPENAI_API_KEY not set");
        return;
    }

    let provider = OpenAiProvider::from_env().expect("Failed to create provider");

    let request = CompletionRequest {
        model: "gpt-4o-mini".to_string(),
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
    assert!(
        content.to_lowercase().contains("hello"),
        "Response should contain 'hello'"
    );
}

#[tokio::test]
async fn test_openai_system_message() {
    if !has_openai_key() {
        eprintln!("Skipping test: OPENAI_API_KEY not set");
        return;
    }

    let provider = OpenAiProvider::from_env().expect("Failed to create provider");

    let request = CompletionRequest {
        model: "gpt-4o-mini".to_string(),
        messages: vec![
            create_message(Role::System, "You are a pirate. Always respond like a pirate."),
            create_message(Role::User, "Say hello."),
        ],
        temperature: Some(0.7),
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
    assert!(!content.is_empty());
}

#[tokio::test]
async fn test_openai_conversation_context() {
    if !has_openai_key() {
        eprintln!("Skipping test: OPENAI_API_KEY not set");
        return;
    }

    let provider = OpenAiProvider::from_env().expect("Failed to create provider");

    let request = CompletionRequest {
        model: "gpt-4o-mini".to_string(),
        messages: vec![
            create_message(Role::User, "My name is Alice."),
            create_message(Role::Assistant, "Hello Alice! Nice to meet you."),
            create_message(Role::User, "What is my name?"),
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
        content.to_lowercase().contains("alice"),
        "Response should remember the name Alice"
    );
}

// =============================================================================
// Token Usage Tests
// =============================================================================

#[tokio::test]
async fn test_openai_token_usage() {
    if !has_openai_key() {
        eprintln!("Skipping test: OPENAI_API_KEY not set");
        return;
    }

    let provider = OpenAiProvider::from_env().expect("Failed to create provider");

    let request = CompletionRequest {
        model: "gpt-4o-mini".to_string(),
        messages: vec![create_message(Role::User, "Hi")],
        temperature: Some(0.0),
        max_tokens: Some(10),
        top_p: None,
        stop: None,
        tools: None,
        tool_choice: None,
    };

    let response = provider.complete(&request).await.expect("Should complete");

    // Response should include usage information
    assert!(response.usage.prompt_tokens > 0, "Should have prompt tokens");
    assert!(response.usage.completion_tokens > 0, "Should have completion tokens");
    assert!(
        response.usage.total_tokens == response.usage.prompt_tokens + response.usage.completion_tokens,
        "Total should equal prompt + completion"
    );
}

// =============================================================================
// Error Handling Tests
// =============================================================================

#[tokio::test]
async fn test_openai_invalid_model() {
    if !has_openai_key() {
        eprintln!("Skipping test: OPENAI_API_KEY not set");
        return;
    }

    let provider = OpenAiProvider::from_env().expect("Failed to create provider");

    let request = CompletionRequest {
        model: "nonexistent-model-xyz".to_string(),
        messages: vec![create_message(Role::User, "Hello")],
        temperature: None,
        max_tokens: None,
        top_p: None,
        stop: None,
        tools: None,
        tool_choice: None,
    };

    let response = provider.complete(&request).await;
    assert!(response.is_err(), "Should fail with invalid model");
}

#[tokio::test]
async fn test_openai_invalid_api_key() {
    let provider = OpenAiProvider::new(ProviderConfig {
        name: "openai".to_string(),
        api_key: Some("invalid-key".to_string()),
        base_url: None,
        timeout_ms: 30_000,
        max_retries: 0,
        extra: Default::default(),
    });

    let request = CompletionRequest {
        model: "gpt-4o-mini".to_string(),
        messages: vec![create_message(Role::User, "Hello")],
        temperature: None,
        max_tokens: None,
        top_p: None,
        stop: None,
        tools: None,
        tool_choice: None,
    };

    let response = provider.complete(&request).await;
    assert!(response.is_err(), "Should fail with invalid API key");
}

// =============================================================================
// Max Tokens Tests
// =============================================================================

#[tokio::test]
async fn test_openai_respects_max_tokens() {
    if !has_openai_key() {
        eprintln!("Skipping test: OPENAI_API_KEY not set");
        return;
    }

    let provider = OpenAiProvider::from_env().expect("Failed to create provider");

    let request = CompletionRequest {
        model: "gpt-4o-mini".to_string(),
        messages: vec![create_message(Role::User, "Write a very long story about a dragon.")],
        temperature: Some(0.7),
        max_tokens: Some(5), // Very small limit
        top_p: None,
        stop: None,
        tools: None,
        tool_choice: None,
    };

    let response = provider.complete(&request).await.expect("Should complete");

    // Response should be truncated due to max_tokens
    let content = response.content.unwrap_or_default();
    // Note: Token count != word count, but response should be short
    assert!(
        content.split_whitespace().count() <= 20,
        "Response should be short due to max_tokens"
    );
}
