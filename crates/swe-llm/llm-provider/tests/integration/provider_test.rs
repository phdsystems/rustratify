/// Integration tests for LLM providers
///
/// These tests verify provider configuration and basic functionality
/// without making actual API calls.

use llm_provider::{
    CompletionRequest, Message, MessageContent, ProviderConfig, Role,
    AnthropicProvider, GeminiProvider, OpenAiProvider, AsyncLlmProvider,
};

/// Helper function to create a provider config with an API key
fn create_config(name: &str, api_key: &str) -> ProviderConfig {
    ProviderConfig {
        name: name.to_string(),
        api_key: Some(api_key.to_string()),
        base_url: None,
        timeout_ms: 30_000,
        max_retries: 3,
        extra: Default::default(),
    }
}

/// Helper function to create a provider config with empty API key
fn create_empty_config(name: &str) -> ProviderConfig {
    ProviderConfig {
        name: name.to_string(),
        api_key: Some(String::new()),
        base_url: None,
        timeout_ms: 30_000,
        max_retries: 3,
        extra: Default::default(),
    }
}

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
// OpenAI Provider Tests
// =============================================================================

#[test]
fn test_openai_provider_name() {
    let provider = OpenAiProvider::new(create_config("openai", "test-key"));
    assert_eq!(provider.name(), "openai");
}

#[test]
fn test_openai_provider_models() {
    let provider = OpenAiProvider::new(create_config("openai", "test-key"));
    let models = provider.models();
    assert!(models.contains(&"gpt-4o"));
    assert!(models.contains(&"gpt-4o-mini"));
    assert!(models.contains(&"gpt-4-turbo"));
}

#[test]
fn test_openai_provider_is_configured() {
    let provider = OpenAiProvider::new(create_config("openai", "test-key"));
    assert!(provider.is_configured());

    let empty_provider = OpenAiProvider::new(create_empty_config("openai"));
    assert!(!empty_provider.is_configured());
}

#[test]
fn test_openai_from_env_without_key() {
    // Temporarily unset the env var (save current value)
    let saved = std::env::var("OPENAI_API_KEY").ok();
    std::env::remove_var("OPENAI_API_KEY");

    let result = OpenAiProvider::from_env();
    assert!(result.is_err());

    // Restore env var if it was set
    if let Some(key) = saved {
        std::env::set_var("OPENAI_API_KEY", key);
    }
}

// =============================================================================
// Anthropic Provider Tests
// =============================================================================

#[test]
fn test_anthropic_provider_name() {
    let provider = AnthropicProvider::new(create_config("anthropic", "test-key"));
    assert_eq!(provider.name(), "anthropic");
}

#[test]
fn test_anthropic_provider_models() {
    let provider = AnthropicProvider::new(create_config("anthropic", "test-key"));
    let models = provider.models();
    assert!(models.contains(&"claude-3-5-sonnet-20241022"));
    assert!(models.contains(&"claude-3-opus-20240229"));
    assert!(models.contains(&"claude-3-haiku-20240307"));
}

#[test]
fn test_anthropic_provider_is_configured() {
    let provider = AnthropicProvider::new(create_config("anthropic", "test-key"));
    assert!(provider.is_configured());

    let empty_provider = AnthropicProvider::new(create_empty_config("anthropic"));
    assert!(!empty_provider.is_configured());
}

#[test]
fn test_anthropic_from_env_without_key() {
    let saved = std::env::var("ANTHROPIC_API_KEY").ok();
    std::env::remove_var("ANTHROPIC_API_KEY");

    let result = AnthropicProvider::from_env();
    assert!(result.is_err());

    if let Some(key) = saved {
        std::env::set_var("ANTHROPIC_API_KEY", key);
    }
}

// =============================================================================
// Gemini Provider Tests
// =============================================================================

#[test]
fn test_gemini_provider_name() {
    let provider = GeminiProvider::new(create_config("gemini", "test-key"));
    assert_eq!(provider.name(), "gemini");
}

#[test]
fn test_gemini_provider_models() {
    let provider = GeminiProvider::new(create_config("gemini", "test-key"));
    let models = provider.models();
    assert!(models.contains(&"gemini-1.5-pro"));
    assert!(models.contains(&"gemini-1.5-flash"));
    assert!(models.contains(&"gemini-2.0-flash-exp"));
}

#[test]
fn test_gemini_provider_is_configured() {
    let provider = GeminiProvider::new(create_config("gemini", "test-key"));
    assert!(provider.is_configured());

    let empty_provider = GeminiProvider::new(create_empty_config("gemini"));
    assert!(!empty_provider.is_configured());
}

#[test]
fn test_gemini_from_env_without_key() {
    let saved = std::env::var("GEMINI_API_KEY").ok();
    std::env::remove_var("GEMINI_API_KEY");

    let result = GeminiProvider::from_env();
    assert!(result.is_err());

    if let Some(key) = saved {
        std::env::set_var("GEMINI_API_KEY", key);
    }
}

// =============================================================================
// CompletionRequest Builder Tests
// =============================================================================

#[test]
fn test_completion_request_builder() {
    let request = CompletionRequest {
        model: "gpt-4o".to_string(),
        messages: vec![create_message(Role::User, "Hello")],
        temperature: Some(0.7),
        max_tokens: Some(100),
        top_p: None,
        stop: None,
        tools: None,
        tool_choice: None,
    };

    assert_eq!(request.model, "gpt-4o");
    assert_eq!(request.messages.len(), 1);
    assert_eq!(request.temperature, Some(0.7));
    assert_eq!(request.max_tokens, Some(100));
}

#[test]
fn test_message_roles() {
    let system_msg = create_message(Role::System, "You are helpful");
    assert!(matches!(system_msg.role, Role::System));

    let user_msg = create_message(Role::User, "Hello");
    assert!(matches!(user_msg.role, Role::User));

    let assistant_msg = create_message(Role::Assistant, "Hi there!");
    assert!(matches!(assistant_msg.role, Role::Assistant));
}

// =============================================================================
// Provider Default Model Tests
// =============================================================================

#[test]
fn test_provider_default_models() {
    // Each provider should have a sensible default
    let openai = OpenAiProvider::new(create_config("openai", "key"));
    assert!(!openai.models().is_empty());

    let anthropic = AnthropicProvider::new(create_config("anthropic", "key"));
    assert!(!anthropic.models().is_empty());

    let gemini = GeminiProvider::new(create_config("gemini", "key"));
    assert!(!gemini.models().is_empty());
}
