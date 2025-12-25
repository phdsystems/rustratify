//! E2E tests for Anthropic provider
//!
//! These tests make actual API calls to Anthropic.
//! Requires ANTHROPIC_API_KEY environment variable.

use llm_provider::{
    CompletionRequest, Message, MessageContent, ProviderConfig, Role,
    AnthropicProvider, AsyncLlmProvider,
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

/// Check if Anthropic API key is available
fn has_anthropic_key() -> bool {
    std::env::var("ANTHROPIC_API_KEY").is_ok()
}

// =============================================================================
// Basic Completion Tests
// =============================================================================

#[tokio::test]
async fn test_anthropic_simple_completion() {
    if !has_anthropic_key() {
        eprintln!("Skipping test: ANTHROPIC_API_KEY not set");
        return;
    }

    let provider = AnthropicProvider::from_env().expect("Failed to create provider");

    let request = CompletionRequest {
        model: "claude-3-haiku-20240307".to_string(),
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
async fn test_anthropic_system_message() {
    if !has_anthropic_key() {
        eprintln!("Skipping test: ANTHROPIC_API_KEY not set");
        return;
    }

    let provider = AnthropicProvider::from_env().expect("Failed to create provider");

    let request = CompletionRequest {
        model: "claude-3-haiku-20240307".to_string(),
        messages: vec![
            create_message(Role::System, "You are a helpful assistant that speaks formally."),
            create_message(Role::User, "Say hello."),
        ],
        temperature: Some(0.5),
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
async fn test_anthropic_conversation_context() {
    if !has_anthropic_key() {
        eprintln!("Skipping test: ANTHROPIC_API_KEY not set");
        return;
    }

    let provider = AnthropicProvider::from_env().expect("Failed to create provider");

    let request = CompletionRequest {
        model: "claude-3-haiku-20240307".to_string(),
        messages: vec![
            create_message(Role::User, "My favorite color is blue."),
            create_message(Role::Assistant, "Blue is a lovely color!"),
            create_message(Role::User, "What is my favorite color?"),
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
        content.to_lowercase().contains("blue"),
        "Response should remember the color blue"
    );
}

// =============================================================================
// Error Handling Tests
// =============================================================================

#[tokio::test]
async fn test_anthropic_invalid_api_key() {
    let provider = AnthropicProvider::new(ProviderConfig {
        name: "anthropic".to_string(),
        api_key: Some("invalid-key".to_string()),
        base_url: None,
        timeout_ms: 30_000,
        max_retries: 0,
        extra: Default::default(),
    });

    let request = CompletionRequest {
        model: "claude-3-haiku-20240307".to_string(),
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
async fn test_anthropic_invalid_model() {
    if !has_anthropic_key() {
        eprintln!("Skipping test: ANTHROPIC_API_KEY not set");
        return;
    }

    let provider = AnthropicProvider::from_env().expect("Failed to create provider");

    let request = CompletionRequest {
        model: "nonexistent-claude-model".to_string(),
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
async fn test_anthropic_haiku_model() {
    if !has_anthropic_key() {
        eprintln!("Skipping test: ANTHROPIC_API_KEY not set");
        return;
    }

    let provider = AnthropicProvider::from_env()
        .expect("Failed to create provider");

    let request = CompletionRequest {
        model: "claude-3-haiku-20240307".to_string(),
        messages: vec![create_message(Role::User, "What is 2+2? Answer with just the number.")],
        temperature: Some(0.0),
        max_tokens: Some(10),
        top_p: None,
        stop: None,
        tools: None,
        tool_choice: None,
    };

    let response = provider.complete(&request).await;
    assert!(response.is_ok(), "Haiku model should work");

    let response = response.unwrap();
    let content = response.content.unwrap_or_default();
    assert!(content.contains("4"), "Should return correct answer");
}
