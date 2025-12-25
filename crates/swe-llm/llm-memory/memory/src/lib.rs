//! # llm-memory
//!
//! LLM conversation memory management following the SEA (SPI-Extension-API) pattern.
//!
//! This crate provides a complete solution for managing conversation memory in LLM applications,
//! including storage, retrieval, and semantic search capabilities.
//!
//! ## Architecture
//!
//! The module follows the SEA pattern with five sub-crates:
//!
//! - `llm-memory-common`: Common types, errors, and data structures
//! - `llm-memory-spi`: Service Provider Interface for storage backends
//! - `llm-memory-api`: High-level API traits for memory management
//! - `llm-memory-core`: Core implementations (in-memory storage, default service)
//! - `llm-memory`: Facade crate with convenience functions
//!
//! ## Example
//!
//! ```rust
//! use llm_memory::{create_in_memory_service, ConversationId, MemoryService};
//! use llm_provider::{Message, MessageContent, Role};
//!
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() {
//! // Create an in-memory service
//! let service = create_in_memory_service();
//! let conversation_id = ConversationId::new("my-conversation");
//!
//! // Add a message
//! let message = Message {
//!     role: Role::User,
//!     content: MessageContent::Text("Hello!".to_string()),
//!     name: None,
//!     tool_call_id: None,
//! };
//! service.add(&conversation_id, message).await.unwrap();
//!
//! // Get history
//! let history = service.get_history(&conversation_id, 10).await.unwrap();
//! assert_eq!(history.len(), 1);
//! # }
//! ```

// Re-export common types and errors
pub use llm_memory_common::{
    ConversationId, MemoryConfig, MemoryEntry, MemoryError, MemoryId, MemoryQuery,
    MemoryResult as MemoryResultType,
};

// Re-export SPI traits
pub use llm_memory_spi::MemoryStorageProvider;

// Re-export API traits
pub use llm_memory_api::MemoryService;

// Re-export core implementations
pub use llm_memory_core::{DefaultMemoryService, InMemoryStorageProvider};

// Re-export llm-common types for convenience
pub use llm_provider::{Message, MessageContent, Role};

use std::sync::Arc;

/// Create a new in-memory memory service
///
/// This is a convenience function that creates a `DefaultMemoryService`
/// backed by an `InMemoryStorageProvider`.
///
/// # Returns
///
/// A boxed memory service ready to use
///
/// # Example
///
/// ```rust
/// use llm_memory::create_in_memory_service;
///
/// let service = create_in_memory_service();
/// ```
pub fn create_in_memory_service() -> Arc<dyn MemoryService> {
    let provider = InMemoryStorageProvider::new();
    Arc::new(DefaultMemoryService::new(provider))
}

/// Create a new in-memory memory service with a custom name
///
/// # Arguments
///
/// * `name` - A custom name for the storage provider
///
/// # Returns
///
/// A boxed memory service ready to use
pub fn create_in_memory_service_with_name(name: impl Into<String>) -> Arc<dyn MemoryService> {
    let provider = InMemoryStorageProvider::with_name(name);
    Arc::new(DefaultMemoryService::new(provider))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_in_memory_service() {
        let service = create_in_memory_service();
        let conversation_id = ConversationId::new("test");

        let message = Message {
            role: Role::User,
            content: MessageContent::Text("Hello!".to_string()),
            name: None,
            tool_call_id: None,
        };

        let id = service.add(&conversation_id, message).await.unwrap();
        assert!(!id.as_str().is_empty());

        let history = service.get_history(&conversation_id, 10).await.unwrap();
        assert_eq!(history.len(), 1);
    }

    #[tokio::test]
    async fn test_full_workflow() {
        let service = create_in_memory_service();
        let conversation_id = ConversationId::new("workflow-test");

        // Add multiple messages
        for i in 0..5 {
            let message = Message {
                role: if i % 2 == 0 { Role::User } else { Role::Assistant },
                content: MessageContent::Text(format!("Message {}", i)),
                name: None,
                tool_call_id: None,
            };
            service.add(&conversation_id, message).await.unwrap();
        }

        // Get history
        let history = service.get_history(&conversation_id, 10).await.unwrap();
        assert_eq!(history.len(), 5);

        // Search
        let results = service
            .search(&conversation_id, "Message", 10)
            .await
            .unwrap();
        assert!(!results.is_empty());

        // Clear
        let cleared = service.clear(&conversation_id).await.unwrap();
        assert_eq!(cleared, 5);

        let empty_history = service.get_history(&conversation_id, 10).await.unwrap();
        assert_eq!(empty_history.len(), 0);
    }
}
