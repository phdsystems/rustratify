//! E2E tests for memory workflows
//!
//! These tests verify complete memory management workflows.

use llm_provider::{Message, MessageContent, Role};
use llm_memory_api::MemoryService;
use llm_memory_common::ConversationId;
use llm_memory_core::{providers::InMemoryStorageProvider, DefaultMemoryService};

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
// Complete Workflow Tests
// =============================================================================

#[tokio::test]
async fn test_complete_conversation_workflow() {
    let service = create_test_service();
    let conversation_id = ConversationId::new("e2e-test-conv");

    // 1. Start conversation with system message
    let system_msg = create_test_message(
        "You are a helpful assistant specializing in mathematics.",
        Role::System,
    );
    service.add(&conversation_id, system_msg).await.unwrap();

    // 2. User asks a question
    let user_msg1 = create_test_message("What is the square root of 144?", Role::User);
    service.add(&conversation_id, user_msg1).await.unwrap();

    // 3. Assistant responds
    let assistant_msg1 = create_test_message(
        "The square root of 144 is 12.",
        Role::Assistant,
    );
    service.add(&conversation_id, assistant_msg1).await.unwrap();

    // 4. User asks follow-up
    let user_msg2 = create_test_message("And what is 12 squared?", Role::User);
    service.add(&conversation_id, user_msg2).await.unwrap();

    // 5. Assistant responds
    let assistant_msg2 = create_test_message("12 squared is 144.", Role::Assistant);
    service.add(&conversation_id, assistant_msg2).await.unwrap();

    // Verify complete history
    let history = service.get_history(&conversation_id, 10).await.unwrap();
    assert_eq!(history.len(), 5);

    // Verify we can search the conversation
    let search_results = service.search(&conversation_id, "square root", 5).await.unwrap();
    assert!(!search_results.is_empty());
}

#[tokio::test]
async fn test_multi_conversation_workflow() {
    let service = create_test_service();

    // Create multiple conversations
    let conv1 = ConversationId::new("conv-math");
    let conv2 = ConversationId::new("conv-science");
    let conv3 = ConversationId::new("conv-history");

    // Add messages to each conversation
    service
        .add(&conv1, create_test_message("Let's discuss mathematics", Role::User))
        .await
        .unwrap();
    service
        .add(&conv1, create_test_message("What is calculus?", Role::User))
        .await
        .unwrap();

    service
        .add(&conv2, create_test_message("Let's discuss science", Role::User))
        .await
        .unwrap();
    service
        .add(&conv2, create_test_message("What is physics?", Role::User))
        .await
        .unwrap();
    service
        .add(&conv2, create_test_message("Tell me about chemistry", Role::User))
        .await
        .unwrap();

    service
        .add(&conv3, create_test_message("Let's discuss history", Role::User))
        .await
        .unwrap();

    // Verify each conversation has correct count
    let history1 = service.get_history(&conv1, 10).await.unwrap();
    let history2 = service.get_history(&conv2, 10).await.unwrap();
    let history3 = service.get_history(&conv3, 10).await.unwrap();

    assert_eq!(history1.len(), 2);
    assert_eq!(history2.len(), 3);
    assert_eq!(history3.len(), 1);

    // Clear one conversation
    service.clear(&conv2).await.unwrap();

    // Verify only conv2 is cleared
    let history1 = service.get_history(&conv1, 10).await.unwrap();
    let history2 = service.get_history(&conv2, 10).await.unwrap();
    let history3 = service.get_history(&conv3, 10).await.unwrap();

    assert_eq!(history1.len(), 2);
    assert_eq!(history2.len(), 0);
    assert_eq!(history3.len(), 1);
}

#[tokio::test]
async fn test_semantic_search_workflow() {
    let service = create_test_service();
    let conversation_id = ConversationId::new("search-test");

    // Add various messages
    let messages = vec![
        "I love programming in Rust",
        "Python is great for data science",
        "JavaScript runs in the browser",
        "The weather is nice today",
        "I went to the beach yesterday",
        "Rust has great memory safety",
        "Machine learning uses Python a lot",
        "TypeScript adds types to JavaScript",
    ];

    for msg in messages {
        service
            .add(&conversation_id, create_test_message(msg, Role::User))
            .await
            .unwrap();
    }

    // Search for programming-related messages
    let programming_results = service.search(&conversation_id, "programming", 10).await.unwrap();
    assert!(!programming_results.is_empty());

    // Search for weather-related messages
    let weather_results = service.search(&conversation_id, "weather beach", 10).await.unwrap();
    assert!(!weather_results.is_empty());
}

#[tokio::test]
async fn test_history_limit_workflow() {
    let service = create_test_service();
    let conversation_id = ConversationId::new("limit-test");

    // Add many messages
    for i in 0..100 {
        let msg = create_test_message(&format!("Message number {}", i), Role::User);
        service.add(&conversation_id, msg).await.unwrap();
    }

    // Get with different limits
    let history_10 = service.get_history(&conversation_id, 10).await.unwrap();
    let history_50 = service.get_history(&conversation_id, 50).await.unwrap();
    let history_all = service.get_history(&conversation_id, 1000).await.unwrap();

    assert_eq!(history_10.len(), 10);
    assert_eq!(history_50.len(), 50);
    assert_eq!(history_all.len(), 100);
}

#[tokio::test]
async fn test_conversation_lifecycle() {
    let service = create_test_service();
    let conversation_id = ConversationId::new("lifecycle-test");

    // 1. Start empty
    let history = service.get_history(&conversation_id, 10).await.unwrap();
    assert!(history.is_empty());

    // 2. Add messages
    for i in 0..5 {
        let role = if i % 2 == 0 { Role::User } else { Role::Assistant };
        let msg = create_test_message(&format!("Message {}", i), role);
        service.add(&conversation_id, msg).await.unwrap();
    }

    // 3. Verify messages
    let history = service.get_history(&conversation_id, 10).await.unwrap();
    assert_eq!(history.len(), 5);

    // 4. Search
    let results = service.search(&conversation_id, "Message", 3).await.unwrap();
    assert!(results.len() <= 3);

    // 5. Clear
    let cleared = service.clear(&conversation_id).await.unwrap();
    assert_eq!(cleared, 5);

    // 6. Verify empty
    let history = service.get_history(&conversation_id, 10).await.unwrap();
    assert!(history.is_empty());
}

// =============================================================================
// Stress Tests
// =============================================================================

#[tokio::test]
async fn test_high_volume_messages() {
    let service = create_test_service();
    let conversation_id = ConversationId::new("stress-test");

    // Add 1000 messages
    for i in 0..1000 {
        let msg = create_test_message(&format!("Stress test message {}", i), Role::User);
        service.add(&conversation_id, msg).await.unwrap();
    }

    // Verify all messages stored
    let history = service.get_history(&conversation_id, 10000).await.unwrap();
    assert_eq!(history.len(), 1000);

    // Clear and verify
    let cleared = service.clear(&conversation_id).await.unwrap();
    assert_eq!(cleared, 1000);
}

#[tokio::test]
async fn test_many_conversations() {
    let service = create_test_service();

    // Create 100 conversations
    for i in 0..100 {
        let conversation_id = ConversationId::new(&format!("conv-{}", i));
        let msg = create_test_message(&format!("Message for conv {}", i), Role::User);
        service.add(&conversation_id, msg).await.unwrap();
    }

    // Verify each conversation exists
    for i in 0..100 {
        let conversation_id = ConversationId::new(&format!("conv-{}", i));
        let history = service.get_history(&conversation_id, 10).await.unwrap();
        assert_eq!(history.len(), 1);
    }
}
