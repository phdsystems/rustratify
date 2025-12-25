/// Integration tests for memory storage providers
///
/// These tests verify provider functionality for memory storage.

use llm_provider::{Message, MessageContent, Role};
use llm_memory_common::{ConversationId, MemoryEntry, MemoryQuery};
use llm_memory_core::providers::InMemoryStorageProvider;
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

fn create_test_entry(conversation_id: &ConversationId, content: &str, role: Role) -> MemoryEntry {
    MemoryEntry::new(conversation_id.clone(), create_test_message(content, role))
}

// =============================================================================
// InMemoryStorageProvider Tests
// =============================================================================

#[test]
fn test_provider_name() {
    let provider = InMemoryStorageProvider::new();
    assert_eq!(provider.name(), "in-memory");
}

#[test]
fn test_provider_custom_name() {
    let provider = InMemoryStorageProvider::with_name("custom-memory");
    assert_eq!(provider.name(), "custom-memory");
}

#[test]
fn test_provider_default() {
    let provider = InMemoryStorageProvider::default();
    assert_eq!(provider.name(), "in-memory");
}

// =============================================================================
// Store and Get Tests
// =============================================================================

#[test]
fn test_store_and_get() {
    let provider = InMemoryStorageProvider::new();
    let conversation_id = ConversationId::new("test-conv");
    let entry = create_test_entry(&conversation_id, "Hello, world!", Role::User);
    let entry_id = entry.id.clone();

    let stored_id = provider.store(entry).expect("Should store entry");
    assert_eq!(stored_id, entry_id);

    let retrieved = provider.get(&stored_id).expect("Should get entry");
    assert!(retrieved.is_some());

    let retrieved = retrieved.unwrap();
    assert_eq!(retrieved.id, entry_id);
    assert_eq!(retrieved.conversation_id, conversation_id);
}

#[test]
fn test_get_nonexistent() {
    let provider = InMemoryStorageProvider::new();
    let fake_id = llm_memory_common::MemoryId::new();

    let result = provider.get(&fake_id).expect("Should not error");
    assert!(result.is_none());
}

#[test]
fn test_store_multiple_entries() {
    let provider = InMemoryStorageProvider::new();
    let conversation_id = ConversationId::new("test-conv");

    let entry1 = create_test_entry(&conversation_id, "First message", Role::User);
    let entry2 = create_test_entry(&conversation_id, "Second message", Role::Assistant);
    let entry3 = create_test_entry(&conversation_id, "Third message", Role::User);

    let id1 = provider.store(entry1).expect("Should store");
    let id2 = provider.store(entry2).expect("Should store");
    let id3 = provider.store(entry3).expect("Should store");

    // All IDs should be unique
    assert_ne!(id1, id2);
    assert_ne!(id2, id3);
    assert_ne!(id1, id3);

    // All should be retrievable
    assert!(provider.get(&id1).unwrap().is_some());
    assert!(provider.get(&id2).unwrap().is_some());
    assert!(provider.get(&id3).unwrap().is_some());
}

// =============================================================================
// List Tests
// =============================================================================

#[test]
fn test_list_empty() {
    let provider = InMemoryStorageProvider::new();
    let conversation_id = ConversationId::new("empty-conv");

    let entries = provider.list(&conversation_id, 10).expect("Should list");
    assert!(entries.is_empty());
}

#[test]
fn test_list_entries() {
    let provider = InMemoryStorageProvider::new();
    let conversation_id = ConversationId::new("test-conv");

    for i in 0..5 {
        let entry = create_test_entry(&conversation_id, &format!("Message {}", i), Role::User);
        provider.store(entry).unwrap();
    }

    let entries = provider.list(&conversation_id, 10).expect("Should list");
    assert_eq!(entries.len(), 5);
}

#[test]
fn test_list_with_limit() {
    let provider = InMemoryStorageProvider::new();
    let conversation_id = ConversationId::new("test-conv");

    for i in 0..10 {
        let entry = create_test_entry(&conversation_id, &format!("Message {}", i), Role::User);
        provider.store(entry).unwrap();
    }

    // Limit to 5
    let entries = provider.list(&conversation_id, 5).expect("Should list");
    assert_eq!(entries.len(), 5);

    // Limit to 3
    let entries = provider.list(&conversation_id, 3).expect("Should list");
    assert_eq!(entries.len(), 3);
}

#[test]
fn test_list_different_conversations() {
    let provider = InMemoryStorageProvider::new();
    let conv1 = ConversationId::new("conv-1");
    let conv2 = ConversationId::new("conv-2");

    // Add to conv1
    for i in 0..3 {
        let entry = create_test_entry(&conv1, &format!("Conv1 Message {}", i), Role::User);
        provider.store(entry).unwrap();
    }

    // Add to conv2
    for i in 0..5 {
        let entry = create_test_entry(&conv2, &format!("Conv2 Message {}", i), Role::User);
        provider.store(entry).unwrap();
    }

    let entries1 = provider.list(&conv1, 10).expect("Should list");
    let entries2 = provider.list(&conv2, 10).expect("Should list");

    assert_eq!(entries1.len(), 3);
    assert_eq!(entries2.len(), 5);
}

// =============================================================================
// Search Tests
// =============================================================================

#[test]
fn test_search_by_text() {
    let provider = InMemoryStorageProvider::new();
    let conversation_id = ConversationId::new("test-conv");

    let entry1 = create_test_entry(&conversation_id, "The weather is nice today", Role::User);
    let entry2 = create_test_entry(&conversation_id, "Tell me about programming", Role::User);
    let entry3 = create_test_entry(&conversation_id, "How's the weather tomorrow?", Role::User);

    provider.store(entry1).unwrap();
    provider.store(entry2).unwrap();
    provider.store(entry3).unwrap();

    let query = MemoryQuery::new(conversation_id.clone(), "weather".to_string());
    let results = provider.search(&query).expect("Should search");

    // Should find some results
    assert!(!results.is_empty(), "Should find at least one result");

    // Results should have non-negative similarity scores
    for (_entry, score) in &results {
        assert!(*score >= 0.0, "Scores should be non-negative");
    }

    // At least one result should have positive score for matching query
    let has_positive_score = results.iter().any(|(_, score)| *score > 0.0);
    assert!(has_positive_score, "At least one result should have positive score");
}

#[test]
fn test_search_with_limit() {
    let provider = InMemoryStorageProvider::new();
    let conversation_id = ConversationId::new("test-conv");

    for i in 0..10 {
        let entry = create_test_entry(
            &conversation_id,
            &format!("This is message number {} about cats", i),
            Role::User,
        );
        provider.store(entry).unwrap();
    }

    let query = MemoryQuery::new(conversation_id.clone(), "cats".to_string()).with_limit(3);
    let results = provider.search(&query).expect("Should search");

    assert!(results.len() <= 3, "Should respect limit");
}

#[test]
fn test_search_no_matches() {
    let provider = InMemoryStorageProvider::new();
    let conversation_id = ConversationId::new("test-conv");

    let entry = create_test_entry(&conversation_id, "Hello world", Role::User);
    provider.store(entry).unwrap();

    let query = MemoryQuery::new(conversation_id.clone(), "xyz123abc".to_string());
    let results = provider.search(&query).expect("Should search");

    // Should return empty or very low similarity results
    assert!(results.is_empty() || results.iter().all(|(_, score)| *score < 0.5));
}

// =============================================================================
// Clear Tests
// =============================================================================

#[test]
fn test_clear() {
    let provider = InMemoryStorageProvider::new();
    let conversation_id = ConversationId::new("test-conv");

    for i in 0..5 {
        let entry = create_test_entry(&conversation_id, &format!("Message {}", i), Role::User);
        provider.store(entry).unwrap();
    }

    let count = provider.clear(&conversation_id).expect("Should clear");
    assert_eq!(count, 5);

    let entries = provider.list(&conversation_id, 10).expect("Should list");
    assert!(entries.is_empty());
}

#[test]
fn test_clear_empty() {
    let provider = InMemoryStorageProvider::new();
    let conversation_id = ConversationId::new("empty-conv");

    let count = provider.clear(&conversation_id).expect("Should clear");
    assert_eq!(count, 0);
}

#[test]
fn test_clear_one_conversation_doesnt_affect_others() {
    let provider = InMemoryStorageProvider::new();
    let conv1 = ConversationId::new("conv-1");
    let conv2 = ConversationId::new("conv-2");

    // Add entries to both
    for i in 0..3 {
        let entry1 = create_test_entry(&conv1, &format!("Conv1 {}", i), Role::User);
        let entry2 = create_test_entry(&conv2, &format!("Conv2 {}", i), Role::User);
        provider.store(entry1).unwrap();
        provider.store(entry2).unwrap();
    }

    // Clear only conv1
    provider.clear(&conv1).expect("Should clear");

    // conv1 should be empty
    let entries1 = provider.list(&conv1, 10).expect("Should list");
    assert!(entries1.is_empty());

    // conv2 should still have entries
    let entries2 = provider.list(&conv2, 10).expect("Should list");
    assert_eq!(entries2.len(), 3);
}

// =============================================================================
// Concurrent Access Tests
// =============================================================================

#[test]
fn test_concurrent_reads() {
    use std::sync::Arc;
    use std::thread;

    let provider = Arc::new(InMemoryStorageProvider::new());
    let conversation_id = ConversationId::new("test-conv");

    // Add some entries
    for i in 0..10 {
        let entry = create_test_entry(&conversation_id, &format!("Message {}", i), Role::User);
        provider.store(entry).unwrap();
    }

    // Spawn multiple reader threads
    let mut handles = vec![];
    for _ in 0..5 {
        let provider = Arc::clone(&provider);
        let conv_id = conversation_id.clone();
        handles.push(thread::spawn(move || {
            let entries = provider.list(&conv_id, 10).unwrap();
            assert_eq!(entries.len(), 10);
        }));
    }

    for handle in handles {
        handle.join().expect("Thread should complete");
    }
}
