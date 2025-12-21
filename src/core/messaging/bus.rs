//! Message queue abstraction (L4: Core - Messaging).
//!
//! Publish/subscribe pattern for message passing.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// Message queue error.
#[derive(Debug, thiserror::Error)]
pub enum MessagingError {
    /// Publishing error.
    #[error("Publish error: {0}")]
    Publish(String),
    
    /// Subscription error.
    #[error("Subscription error: {0}")]
    Subscription(String),
    
    /// Serialization error.
    #[error("Serialization error: {0}")]
    Serialization(String),
}

/// Result type for messaging operations.
pub type MessagingResult<T> = Result<T, MessagingError>;

/// Message with metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    /// Message ID.
    pub id: String,
    /// Topic.
    pub topic: String,
    /// Payload.
    pub payload: Vec<u8>,
    /// Timestamp.
    pub timestamp: std::time::SystemTime,
}

impl Message {
    /// Create a new message.
    pub fn new(topic: impl Into<String>, payload: Vec<u8>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            topic: topic.into(),
            payload,
            timestamp: std::time::SystemTime::now(),
        }
    }
    
    /// Deserialize payload.
    pub fn deserialize<T: serde::de::DeserializeOwned>(&self) -> Result<T, serde_json::Error> {
        serde_json::from_slice(&self.payload)
    }
}

/// Message publisher.
#[async_trait]
pub trait Publisher: Send + Sync {
    /// Publish a message.
    async fn publish(&self, message: Message) -> MessagingResult<()>;
    
    /// Publish with JSON payload.
    async fn publish_json<T: Serialize + Send + Sync>(
        &self,
        topic: &str,
        payload: &T,
    ) -> MessagingResult<()> {
        let data = serde_json::to_vec(payload)
            .map_err(|e| MessagingError::Serialization(e.to_string()))?;
        let message = Message::new(topic, data);
        self.publish(message).await
    }
}

/// Message subscriber.
#[async_trait]
pub trait Subscriber: Send + Sync {
    /// Subscribe to a topic.
    async fn subscribe(&self, topic: &str) -> MessagingResult<Box<dyn MessageStream>>;
}

/// Message stream.
#[async_trait]
pub trait MessageStream: Send {
    /// Get next message.
    async fn next(&mut self) -> Option<Message>;
}

/// In-memory message bus.
pub struct InMemoryBus {
    subscribers: std::sync::Arc<std::sync::RwLock<std::collections::HashMap<String, Vec<tokio::sync::mpsc::UnboundedSender<Message>>>>>,
}

impl InMemoryBus {
    /// Create a new in-memory bus.
    pub fn new() -> Self {
        Self {
            subscribers: std::sync::Arc::new(std::sync::RwLock::new(std::collections::HashMap::new())),
        }
    }
}

impl Default for InMemoryBus {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Publisher for InMemoryBus {
    async fn publish(&self, message: Message) -> MessagingResult<()> {
        let subscribers = self.subscribers.read().unwrap();
        
        if let Some(subs) = subscribers.get(&message.topic) {
            for sub in subs {
                let _ = sub.send(message.clone());
            }
        }
        
        Ok(())
    }
}

#[async_trait]
impl Subscriber for InMemoryBus {
    async fn subscribe(&self, topic: &str) -> MessagingResult<Box<dyn MessageStream>> {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        
        let mut subscribers = self.subscribers.write().unwrap();
        subscribers.entry(topic.to_string())
            .or_insert_with(Vec::new)
            .push(tx);
        
        Ok(Box::new(InMemoryStream { rx }))
    }
}

struct InMemoryStream {
    rx: tokio::sync::mpsc::UnboundedReceiver<Message>,
}

#[async_trait]
impl MessageStream for InMemoryStream {
    async fn next(&mut self) -> Option<Message> {
        self.rx.recv().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_in_memory_bus() {
        let bus = InMemoryBus::new();
        
        let mut stream = bus.subscribe("test").await.unwrap();
        
        let message = Message::new("test", b"hello".to_vec());
        bus.publish(message.clone()).await.unwrap();
        
        let received = stream.next().await.unwrap();
        assert_eq!(received.topic, "test");
        assert_eq!(received.payload, b"hello");
    }
}
