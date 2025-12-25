use llm_memory_common::{ConversationId, MemoryEntry, MemoryId, MemoryQuery, MemoryResult};
use llm_memory_spi::MemoryStorageProvider;
use std::any::Any;
use std::collections::HashMap;
use std::sync::RwLock;

/// In-memory storage provider using HashMap
///
/// This provider stores all memory entries in RAM using a HashMap.
/// It's suitable for development, testing, and scenarios where
/// persistence is not required.
#[derive(Debug)]
pub struct InMemoryStorageProvider {
    name: String,
    entries: RwLock<HashMap<MemoryId, MemoryEntry>>,
    conversation_index: RwLock<HashMap<ConversationId, Vec<MemoryId>>>,
}

impl InMemoryStorageProvider {
    /// Create a new in-memory storage provider
    pub fn new() -> Self {
        Self {
            name: "in-memory".to_string(),
            entries: RwLock::new(HashMap::new()),
            conversation_index: RwLock::new(HashMap::new()),
        }
    }

    /// Create a new in-memory storage provider with a custom name
    pub fn with_name(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            entries: RwLock::new(HashMap::new()),
            conversation_index: RwLock::new(HashMap::new()),
        }
    }
}

impl Default for InMemoryStorageProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryStorageProvider for InMemoryStorageProvider {
    fn name(&self) -> &str {
        &self.name
    }

    fn store(&self, entry: MemoryEntry) -> MemoryResult<MemoryId> {
        let id = entry.id.clone();
        let conversation_id = entry.conversation_id.clone();

        // Store the entry
        let mut entries = self.entries.write().unwrap();
        entries.insert(id.clone(), entry);

        // Update the conversation index
        let mut index = self.conversation_index.write().unwrap();
        index
            .entry(conversation_id)
            .or_insert_with(Vec::new)
            .push(id.clone());

        Ok(id)
    }

    fn get(&self, id: &MemoryId) -> MemoryResult<Option<MemoryEntry>> {
        let entries = self.entries.read().unwrap();
        Ok(entries.get(id).cloned())
    }

    fn list(
        &self,
        conversation_id: &ConversationId,
        limit: usize,
    ) -> MemoryResult<Vec<MemoryEntry>> {
        let index = self.conversation_index.read().unwrap();
        let entries_lock = self.entries.read().unwrap();

        let entry_ids = match index.get(conversation_id) {
            Some(ids) => ids,
            None => return Ok(Vec::new()),
        };

        // Collect entries and sort by timestamp (newest first)
        let mut entries: Vec<MemoryEntry> = entry_ids
            .iter()
            .filter_map(|id| entries_lock.get(id))
            .cloned()
            .collect();

        entries.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

        // Apply limit
        if entries.len() > limit {
            entries.truncate(limit);
        }

        Ok(entries)
    }

    fn search(&self, query: &MemoryQuery) -> MemoryResult<Vec<(MemoryEntry, f32)>> {
        // Get all entries for the conversation
        let entries = self.list(&query.conversation_id, usize::MAX)?;

        // For now, implement simple text-based search
        // In a real implementation, this would use embeddings and cosine similarity
        let query_lower = query.query_text.to_lowercase();
        let min_similarity = query.min_similarity.unwrap_or(0.0);

        let mut results: Vec<(MemoryEntry, f32)> = entries
            .into_iter()
            .filter_map(|entry| {
                // Simple text matching as a placeholder for semantic search
                let content = match &entry.message.content {
                    llm_provider::MessageContent::Text(text) => text.to_lowercase(),
                    llm_provider::MessageContent::Parts(parts) => {
                        parts
                            .iter()
                            .filter_map(|part| match part {
                                llm_provider::ContentPart::Text { text } => Some(text.clone()),
                                _ => None,
                            })
                            .collect::<Vec<_>>()
                            .join(" ")
                            .to_lowercase()
                    }
                };

                // Calculate simple similarity score based on term presence
                let similarity = if content.contains(&query_lower) {
                    0.8 // High similarity if query is contained in content
                } else {
                    let query_terms: Vec<&str> = query_lower.split_whitespace().collect();
                    let matched_terms = query_terms
                        .iter()
                        .filter(|term| content.contains(*term))
                        .count();

                    if query_terms.is_empty() {
                        0.0
                    } else {
                        (matched_terms as f32) / (query_terms.len() as f32) * 0.6
                    }
                };

                if similarity >= min_similarity {
                    Some((entry, similarity))
                } else {
                    None
                }
            })
            .collect();

        // Sort by similarity (highest first)
        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

        // Apply limit
        if results.len() > query.limit {
            results.truncate(query.limit);
        }

        Ok(results)
    }

    fn clear(&self, conversation_id: &ConversationId) -> MemoryResult<usize> {
        let mut index = self.conversation_index.write().unwrap();
        let mut entries = self.entries.write().unwrap();

        let entry_ids = match index.remove(conversation_id) {
            Some(ids) => ids,
            None => return Ok(0),
        };

        let count = entry_ids.len();

        // Remove all entries
        for id in entry_ids {
            entries.remove(&id);
        }

        Ok(count)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use llm_provider::{Message, MessageContent, Role};

    fn create_test_message(content: &str, role: Role) -> Message {
        Message {
            role,
            content: MessageContent::Text(content.to_string()),
            name: None,
            tool_call_id: None,
        }
    }

    #[test]
    fn test_store_and_get() {
        let provider = InMemoryStorageProvider::new();
        let conversation_id = ConversationId::new("test-conv");
        let message = create_test_message("Hello, world!", Role::User);
        let entry = MemoryEntry::new(conversation_id, message);
        let entry_id = entry.id.clone();

        let stored_id = provider.store(entry).unwrap();
        assert_eq!(stored_id, entry_id);

        let retrieved = provider.get(&stored_id).unwrap();
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().id, entry_id);
    }

    #[test]
    fn test_list() {
        let provider = InMemoryStorageProvider::new();
        let conversation_id = ConversationId::new("test-conv");

        // Store multiple entries
        for i in 0..5 {
            let message = create_test_message(&format!("Message {}", i), Role::User);
            let entry = MemoryEntry::new(conversation_id.clone(), message);
            provider.store(entry).unwrap();
        }

        let entries = provider.list(&conversation_id, 10).unwrap();
        assert_eq!(entries.len(), 5);
    }

    #[test]
    fn test_clear() {
        let provider = InMemoryStorageProvider::new();
        let conversation_id = ConversationId::new("test-conv");

        // Store entries
        for i in 0..3 {
            let message = create_test_message(&format!("Message {}", i), Role::User);
            let entry = MemoryEntry::new(conversation_id.clone(), message);
            provider.store(entry).unwrap();
        }

        let count = provider.clear(&conversation_id).unwrap();
        assert_eq!(count, 3);

        let entries = provider.list(&conversation_id, 10).unwrap();
        assert_eq!(entries.len(), 0);
    }
}
