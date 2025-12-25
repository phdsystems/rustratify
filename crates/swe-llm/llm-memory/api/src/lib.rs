use async_trait::async_trait;
use llm_provider::Message;
use llm_memory_spi::{ConversationId, MemoryId, MemoryResult};

// Re-export types from spi for convenience
pub use llm_memory_spi::{
    ConversationId as ApiConversationId,
    MemoryConfig,
    MemoryEntry,
    MemoryError,
    MemoryId as ApiMemoryId,
    MemoryQuery,
    MemoryResult as ApiMemoryResult,
    MemoryRetrievalResult,
};

/// High-level API for memory management
///
/// This trait provides a convenient interface for managing conversation memory,
/// abstracting away the details of storage and retrieval.
#[async_trait]
pub trait MemoryService: Send + Sync {
    /// Add a new message to conversation memory
    ///
    /// # Arguments
    /// * `conversation_id` - The conversation to add the message to
    /// * `message` - The message to add
    ///
    /// # Returns
    /// The ID of the created memory entry
    async fn add(
        &self,
        conversation_id: &ConversationId,
        message: Message,
    ) -> MemoryResult<MemoryId>;

    /// Get the message history for a conversation
    ///
    /// # Arguments
    /// * `conversation_id` - The conversation to get history for
    /// * `limit` - Maximum number of messages to return
    ///
    /// # Returns
    /// A vector of messages, ordered by timestamp (newest first)
    async fn get_history(
        &self,
        conversation_id: &ConversationId,
        limit: usize,
    ) -> MemoryResult<Vec<Message>>;

    /// Search for messages semantically similar to a query
    ///
    /// # Arguments
    /// * `conversation_id` - The conversation to search within
    /// * `query` - The search query text
    /// * `limit` - Maximum number of results to return
    ///
    /// # Returns
    /// A vector of messages matching the query
    async fn search(
        &self,
        conversation_id: &ConversationId,
        query: &str,
        limit: usize,
    ) -> MemoryResult<Vec<Message>>;

    /// Clear all messages for a conversation
    ///
    /// # Arguments
    /// * `conversation_id` - The conversation to clear
    ///
    /// # Returns
    /// The number of messages deleted
    async fn clear(&self, conversation_id: &ConversationId) -> MemoryResult<usize>;
}
