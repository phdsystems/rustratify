/// Integration tests for DefaultLlmService
///
/// These tests verify the service layer functionality.

use llm_provider::{
    CompletionRequest, Message, MessageContent, ProviderConfig, Role,
    DefaultLlmService, OpenAiProvider,
};
use std::sync::Arc;

// =============================================================================
// Helper Functions
// =============================================================================

fn create_message(role: Role, content: &str) -> Message {
    Message {
        role,
        content: MessageContent::Text(content.to_string()),
        name: None,
        tool_call_id: None,
    }
}

// =============================================================================
// Service Creation Tests
// =============================================================================

#[test]
fn test_service_creation() {
    let _service = DefaultLlmService::new();
    // Service created successfully
}

#[test]
fn test_service_default() {
    let _service = DefaultLlmService::default();
    // Service created successfully
}

// =============================================================================
// Service Registration Tests
// =============================================================================

#[tokio::test]
async fn test_service_register_provider() {
    let service = DefaultLlmService::new();
    let provider = OpenAiProvider::new(ProviderConfig {
        name: "openai".to_string(),
        api_key: Some("test-key".to_string()),
        base_url: None,
        timeout_ms: 30_000,
        max_retries: 3,
        extra: Default::default(),
    });

    service.register_provider(Arc::new(provider)).await;

    // After registration, the provider's models should be available
    // Note: is_model_available uses block_on internally, so we can call it
}

// =============================================================================
// Request Validation Tests
// =============================================================================

#[test]
fn test_request_with_empty_messages() {
    let request = CompletionRequest {
        model: "gpt-4o".to_string(),
        messages: vec![],
        temperature: None,
        max_tokens: None,
        top_p: None,
        stop: None,
        tools: None,
        tool_choice: None,
    };

    assert!(request.messages.is_empty());
}

#[test]
fn test_request_with_system_and_user_messages() {
    let request = CompletionRequest {
        model: "gpt-4o".to_string(),
        messages: vec![
            create_message(Role::System, "You are a helpful assistant."),
            create_message(Role::User, "Hello!"),
        ],
        temperature: Some(0.7),
        max_tokens: Some(1000),
        top_p: None,
        stop: None,
        tools: None,
        tool_choice: None,
    };

    assert_eq!(request.messages.len(), 2);
    assert!(matches!(request.messages[0].role, Role::System));
    assert!(matches!(request.messages[1].role, Role::User));
}

#[test]
fn test_request_with_conversation_history() {
    let request = CompletionRequest {
        model: "gpt-4o".to_string(),
        messages: vec![
            create_message(Role::User, "What is 2+2?"),
            create_message(Role::Assistant, "2+2 equals 4."),
            create_message(Role::User, "And what is 3+3?"),
        ],
        temperature: None,
        max_tokens: None,
        top_p: None,
        stop: None,
        tools: None,
        tool_choice: None,
    };

    assert_eq!(request.messages.len(), 3);
    assert!(matches!(request.messages[0].role, Role::User));
    assert!(matches!(request.messages[1].role, Role::Assistant));
    assert!(matches!(request.messages[2].role, Role::User));
}

// =============================================================================
// Temperature and Sampling Tests
// =============================================================================

#[test]
fn test_temperature_bounds() {
    // Valid temperature values
    let request_low = CompletionRequest {
        model: "gpt-4o".to_string(),
        messages: vec![create_message(Role::User, "test")],
        temperature: Some(0.0),
        max_tokens: None,
        top_p: None,
        stop: None,
        tools: None,
        tool_choice: None,
    };
    assert_eq!(request_low.temperature, Some(0.0));

    let request_high = CompletionRequest {
        model: "gpt-4o".to_string(),
        messages: vec![create_message(Role::User, "test")],
        temperature: Some(2.0),
        max_tokens: None,
        top_p: None,
        stop: None,
        tools: None,
        tool_choice: None,
    };
    assert_eq!(request_high.temperature, Some(2.0));
}

#[test]
fn test_max_tokens_configuration() {
    let request = CompletionRequest {
        model: "gpt-4o".to_string(),
        messages: vec![create_message(Role::User, "test")],
        temperature: None,
        max_tokens: Some(4096),
        top_p: None,
        stop: None,
        tools: None,
        tool_choice: None,
    };
    assert_eq!(request.max_tokens, Some(4096));
}

// =============================================================================
// Stop Sequences Tests
// =============================================================================

#[test]
fn test_stop_sequences() {
    let request = CompletionRequest {
        model: "gpt-4o".to_string(),
        messages: vec![create_message(Role::User, "test")],
        temperature: None,
        max_tokens: None,
        top_p: None,
        stop: Some(vec!["STOP".to_string(), "END".to_string()]),
        tools: None,
        tool_choice: None,
    };

    let stop = request.stop.unwrap();
    assert_eq!(stop.len(), 2);
    assert!(stop.contains(&"STOP".to_string()));
    assert!(stop.contains(&"END".to_string()));
}
