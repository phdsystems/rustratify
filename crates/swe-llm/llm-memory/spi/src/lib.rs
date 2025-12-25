use llm_memory_common::{ConversationId, MemoryEntry, MemoryId, MemoryQuery, MemoryResult};
use std::any::Any;
use std::fmt::Debug;

/// Service Provider Interface for memory storage backends
///
/// Implementations of this trait provide the actual storage mechanism
/// for memory entries, whether in-memory, file-based, or database-backed.
pub trait MemoryStorageProvider: Send + Sync + Debug {
    /// Returns the name of this storage provider
    fn name(&self) -> &str;

    /// Store a new memory entry
    ///
    /// # Arguments
    /// * `entry` - The memory entry to store
    ///
    /// # Returns
    /// The ID of the stored entry
    fn store(&self, entry: MemoryEntry) -> MemoryResult<MemoryId>;

    /// Retrieve a memory entry by ID
    ///
    /// # Arguments
    /// * `id` - The ID of the entry to retrieve
    ///
    /// # Returns
    /// The memory entry if found, None otherwise
    fn get(&self, id: &MemoryId) -> MemoryResult<Option<MemoryEntry>>;

    /// List memory entries for a conversation
    ///
    /// # Arguments
    /// * `conversation_id` - The conversation to list entries for
    /// * `limit` - Maximum number of entries to return
    ///
    /// # Returns
    /// A vector of memory entries, ordered by timestamp (newest first)
    fn list(
        &self,
        conversation_id: &ConversationId,
        limit: usize,
    ) -> MemoryResult<Vec<MemoryEntry>>;

    /// Search memory entries using semantic similarity
    ///
    /// # Arguments
    /// * `query` - The search query parameters
    ///
    /// # Returns
    /// A vector of tuples containing memory entries and their similarity scores
    fn search(&self, query: &MemoryQuery) -> MemoryResult<Vec<(MemoryEntry, f32)>>;

    /// Clear all memory entries for a conversation
    ///
    /// # Arguments
    /// * `conversation_id` - The conversation to clear
    ///
    /// # Returns
    /// The number of entries deleted
    fn clear(&self, conversation_id: &ConversationId) -> MemoryResult<usize>;

    /// Downcast to Any for type checking
    fn as_any(&self) -> &dyn Any;
}
