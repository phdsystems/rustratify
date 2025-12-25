use async_trait::async_trait;
use llm_provider::Message;
use llm_memory_api::MemoryService;
use llm_memory_common::{ConversationId, MemoryEntry, MemoryId, MemoryQuery, MemoryResult};
use llm_memory_spi::MemoryStorageProvider;
use std::sync::Arc;

/// Default implementation of MemoryService
///
/// This service wraps a MemoryStorageProvider and provides a high-level
/// async API for memory management.
#[derive(Debug)]
pub struct DefaultMemoryService<P: MemoryStorageProvider> {
    provider: Arc<P>,
}

impl<P: MemoryStorageProvider> DefaultMemoryService<P> {
    /// Create a new memory service with the given storage provider
    pub fn new(provider: P) -> Self {
        Self {
            provider: Arc::new(provider),
        }
    }

    /// Create a new memory service with an already-wrapped provider
    pub fn from_arc(provider: Arc<P>) -> Self {
        Self { provider }
    }

    /// Get a reference to the underlying storage provider
    pub fn provider(&self) -> &P {
        &self.provider
    }
}

#[async_trait]
impl<P: MemoryStorageProvider> MemoryService for DefaultMemoryService<P> {
    async fn add(
        &self,
        conversation_id: &ConversationId,
        message: Message,
    ) -> MemoryResult<MemoryId> {
        let entry = MemoryEntry::new(conversation_id.clone(), message);
        self.provider.store(entry)
    }

    async fn get_history(
        &self,
        conversation_id: &ConversationId,
        limit: usize,
    ) -> MemoryResult<Vec<Message>> {
        let entries = self.provider.list(conversation_id, limit)?;
        Ok(entries.into_iter().map(|e| e.message).collect())
    }

    async fn search(
        &self,
        conversation_id: &ConversationId,
        query: &str,
        limit: usize,
    ) -> MemoryResult<Vec<Message>> {
        let query = MemoryQuery::new(conversation_id.clone(), query.to_string()).with_limit(limit);
        let results = self.provider.search(&query)?;
        Ok(results.into_iter().map(|(e, _score)| e.message).collect())
    }

    async fn clear(&self, conversation_id: &ConversationId) -> MemoryResult<usize> {
        self.provider.clear(conversation_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::InMemoryStorageProvider;
    use llm_provider::{MessageContent, Role};

    fn create_test_message(content: &str, role: Role) -> Message {
        Message {
            role,
            content: MessageContent::Text(content.to_string()),
            name: None,
            tool_call_id: None,
        }
    }

    #[tokio::test]
    async fn test_add_and_get_history() {
        let provider = InMemoryStorageProvider::new();
        let service = DefaultMemoryService::new(provider);
        let conversation_id = ConversationId::new("test-conv");

        // Add messages
        let msg1 = create_test_message("Hello", Role::User);
        let msg2 = create_test_message("Hi there!", Role::Assistant);

        service.add(&conversation_id, msg1.clone()).await.unwrap();
        service.add(&conversation_id, msg2.clone()).await.unwrap();

        // Get history
        let history = service.get_history(&conversation_id, 10).await.unwrap();
        assert_eq!(history.len(), 2);
    }

    #[tokio::test]
    async fn test_search() {
        let provider = InMemoryStorageProvider::new();
        let service = DefaultMemoryService::new(provider);
        let conversation_id = ConversationId::new("test-conv");

        // Add messages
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
                create_test_message("Tell me about the weather", Role::User),
            )
            .await
            .unwrap();
        service
            .add(
                &conversation_id,
                create_test_message("Hello world", Role::User),
            )
            .await
            .unwrap();

        // Search for weather-related messages
        let results = service
            .search(&conversation_id, "weather", 10)
            .await
            .unwrap();
        // Should find the 2 messages containing "weather"
        assert!(results.len() >= 2);
        assert!(results.len() <= 3);
    }

    #[tokio::test]
    async fn test_clear() {
        let provider = InMemoryStorageProvider::new();
        let service = DefaultMemoryService::new(provider);
        let conversation_id = ConversationId::new("test-conv");

        // Add messages
        for i in 0..5 {
            service
                .add(
                    &conversation_id,
                    create_test_message(&format!("Message {}", i), Role::User),
                )
                .await
                .unwrap();
        }

        // Clear
        let count = service.clear(&conversation_id).await.unwrap();
        assert_eq!(count, 5);

        // Verify cleared
        let history = service.get_history(&conversation_id, 10).await.unwrap();
        assert_eq!(history.len(), 0);
    }
}
