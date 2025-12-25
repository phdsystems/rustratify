/// Integration tests for DefaultMemoryService
///
/// These tests verify the memory service layer functionality.

use llm_provider::{Message, MessageContent, Role};
use llm_memory_api::MemoryService;
use llm_memory_common::ConversationId;
use llm_memory_core::{providers::InMemoryStorageProvider, DefaultMemoryService};
use llm_memory_spi::MemoryStorageProvider;

// =============================================================================
// Helper Functions
// =============================================================================

fn create_test_message(content: &str, role: Role) -> Message {
    Message {
        role,
        content: MessageContent::Text(content.to_string()),
        name: None,
        tool_call_id: None,
    }
}

fn create_test_service() -> DefaultMemoryService<InMemoryStorageProvider> {
    let provider = InMemoryStorageProvider::new();
    DefaultMemoryService::new(provider)
}

// =============================================================================
// Service Creation Tests
// =============================================================================

#[test]
fn test_service_creation() {
    let _service = create_test_service();
    // Service created successfully
}

#[test]
fn test_service_provider_access() {
    let service = create_test_service();
    let provider = service.provider();
    assert_eq!(provider.name(), "in-memory");
}

// =============================================================================
// Add and Get History Tests
// =============================================================================

#[tokio::test]
async fn test_add_single_message() {
    let service = create_test_service();
    let conversation_id = ConversationId::new("test-conv");
    let message = create_test_message("Hello, world!", Role::User);

    let result = service.add(&conversation_id, message).await;
    assert!(result.is_ok(), "Should add message successfully");
}

#[tokio::test]
async fn test_add_and_get_history() {
    let service = create_test_service();
    let conversation_id = ConversationId::new("test-conv");

    // Add messages
    let msg1 = create_test_message("Hello", Role::User);
    let msg2 = create_test_message("Hi there!", Role::Assistant);
    let msg3 = create_test_message("How are you?", Role::User);

    service.add(&conversation_id, msg1).await.unwrap();
    service.add(&conversation_id, msg2).await.unwrap();
    service.add(&conversation_id, msg3).await.unwrap();

    // Get history
    let history = service.get_history(&conversation_id, 10).await.unwrap();
    assert_eq!(history.len(), 3);
}

#[tokio::test]
async fn test_get_history_with_limit() {
    let service = create_test_service();
    let conversation_id = ConversationId::new("test-conv");

    // Add many messages
    for i in 0..10 {
        let msg = create_test_message(&format!("Message {}", i), Role::User);
        service.add(&conversation_id, msg).await.unwrap();
    }

    // Get with limit
    let history = service.get_history(&conversation_id, 5).await.unwrap();
    assert_eq!(history.len(), 5);
}

#[tokio::test]
async fn test_get_history_empty() {
    let service = create_test_service();
    let conversation_id = ConversationId::new("empty-conv");

    let history = service.get_history(&conversation_id, 10).await.unwrap();
    assert!(history.is_empty());
}

// =============================================================================
// Search Tests
// =============================================================================

#[tokio::test]
async fn test_search_messages() {
    let service = create_test_service();
    let conversation_id = ConversationId::new("test-conv");

    // Add messages with different topics
    service
        .add(
            &conversation_id,
            create_test_message("The weather is nice today", Role::User),
        )
        .await
        .unwrap();
    service
        .add(
            &conversation_id,
            create_test_message("Let's discuss programming", Role::User),
        )
        .await
        .unwrap();
    service
        .add(
            &conversation_id,
            create_test_message("What's the weather forecast?", Role::User),
        )
        .await
        .unwrap();

    // Search for weather
    let results = service.search(&conversation_id, "weather", 10).await.unwrap();

    // Should find weather-related messages
    assert!(results.len() >= 2);
}

#[tokio::test]
async fn test_search_with_limit() {
    let service = create_test_service();
    let conversation_id = ConversationId::new("test-conv");

    // Add many messages about the same topic
    for i in 0..10 {
        let msg = create_test_message(&format!("I love dogs, message {}", i), Role::User);
        service.add(&conversation_id, msg).await.unwrap();
    }

    let results = service.search(&conversation_id, "dogs", 3).await.unwrap();
    assert!(results.len() <= 3);
}

// =============================================================================
// Clear Tests
// =============================================================================

#[tokio::test]
async fn test_clear_conversation() {
    let service = create_test_service();
    let conversation_id = ConversationId::new("test-conv");

    // Add messages
    for i in 0..5 {
        let msg = create_test_message(&format!("Message {}", i), Role::User);
        service.add(&conversation_id, msg).await.unwrap();
    }

    // Clear
    let count = service.clear(&conversation_id).await.unwrap();
    assert_eq!(count, 5);

    // Verify cleared
    let history = service.get_history(&conversation_id, 10).await.unwrap();
    assert!(history.is_empty());
}

#[tokio::test]
async fn test_clear_empty_conversation() {
    let service = create_test_service();
    let conversation_id = ConversationId::new("empty-conv");

    let count = service.clear(&conversation_id).await.unwrap();
    assert_eq!(count, 0);
}

// =============================================================================
// Conversation Isolation Tests
// =============================================================================

#[tokio::test]
async fn test_conversation_isolation() {
    let service = create_test_service();
    let conv1 = ConversationId::new("conv-1");
    let conv2 = ConversationId::new("conv-2");

    // Add messages to different conversations
    service
        .add(&conv1, create_test_message("Conv1 message", Role::User))
        .await
        .unwrap();
    service
        .add(&conv2, create_test_message("Conv2 message", Role::User))
        .await
        .unwrap();

    // Each conversation should have its own messages
    let history1 = service.get_history(&conv1, 10).await.unwrap();
    let history2 = service.get_history(&conv2, 10).await.unwrap();

    assert_eq!(history1.len(), 1);
    assert_eq!(history2.len(), 1);
}

// =============================================================================
// Message Role Tests
// =============================================================================

#[tokio::test]
async fn test_different_roles() {
    let service = create_test_service();
    let conversation_id = ConversationId::new("test-conv");

    // Add messages with different roles
    service
        .add(
            &conversation_id,
            create_test_message("You are a helpful assistant.", Role::System),
        )
        .await
        .unwrap();
    service
        .add(
            &conversation_id,
            create_test_message("Hello!", Role::User),
        )
        .await
        .unwrap();
    service
        .add(
            &conversation_id,
            create_test_message("Hi! How can I help?", Role::Assistant),
        )
        .await
        .unwrap();

    let history = service.get_history(&conversation_id, 10).await.unwrap();
    assert_eq!(history.len(), 3);

    // Verify roles are preserved
    let roles: Vec<_> = history.iter().map(|m| &m.role).collect();
    assert!(roles.contains(&&Role::System));
    assert!(roles.contains(&&Role::User));
    assert!(roles.contains(&&Role::Assistant));
}

// =============================================================================
// Async Concurrent Tests
// =============================================================================

#[tokio::test]
async fn test_concurrent_adds() {
    use std::sync::Arc;

    let provider = InMemoryStorageProvider::new();
    let service = Arc::new(DefaultMemoryService::new(provider));
    let conversation_id = ConversationId::new("test-conv");

    // Spawn multiple tasks
    let mut handles = vec![];
    for i in 0..10 {
        let service = Arc::clone(&service);
        let conv_id = conversation_id.clone();
        handles.push(tokio::spawn(async move {
            let msg = create_test_message(&format!("Message {}", i), Role::User);
            service.add(&conv_id, msg).await.unwrap();
        }));
    }

    // Wait for all tasks
    for handle in handles {
        handle.await.unwrap();
    }

    // Verify all messages were added
    let history = service.get_history(&conversation_id, 20).await.unwrap();
    assert_eq!(history.len(), 10);
}
