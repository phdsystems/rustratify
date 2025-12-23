//! Streams tests for Rustratify
//!
//! Tests for event streams, senders, and stream utilities.

use rustratify::prelude::*;
use futures::StreamExt;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

// =============================================================================
// Test Event Types
// =============================================================================

#[derive(Debug, Clone, PartialEq)]
enum TestEvent {
    Start,
    Progress(u32),
    Data(String),
    Complete,
    Error(String),
}

#[derive(Debug, Clone, PartialEq)]
struct SimpleEvent {
    id: u32,
    message: String,
}

// =============================================================================
// create_stream Tests
// =============================================================================

#[tokio::test]
async fn test_create_stream_basic() {
    let (sender, mut stream) = create_stream::<TestEvent>();

    sender.send(TestEvent::Start).await.unwrap();
    drop(sender);

    let event = stream.next().await;
    assert_eq!(event, Some(TestEvent::Start));
}

#[tokio::test]
async fn test_create_stream_multiple_events() {
    let (sender, stream) = create_stream::<String>();

    sender.send("one".to_string()).await.unwrap();
    sender.send("two".to_string()).await.unwrap();
    sender.send("three".to_string()).await.unwrap();
    drop(sender);

    let events: Vec<String> = stream.collect().await;
    assert_eq!(events, vec!["one", "two", "three"]);
}

#[tokio::test]
async fn test_create_stream_order_preserved() {
    let (sender, stream) = create_stream::<u32>();

    for i in 0..100 {
        sender.send(i).await.unwrap();
    }
    drop(sender);

    let events: Vec<u32> = stream.collect().await;
    let expected: Vec<u32> = (0..100).collect();
    assert_eq!(events, expected);
}

#[tokio::test]
async fn test_create_stream_empty() {
    let (sender, stream) = create_stream::<TestEvent>();
    drop(sender);

    let events: Vec<TestEvent> = stream.collect().await;
    assert!(events.is_empty());
}

// =============================================================================
// StreamBuilder Tests
// =============================================================================

#[tokio::test]
async fn test_stream_builder_default_buffer() {
    let (sender, stream) = StreamBuilder::<u32>::new().build();

    sender.send(1).await.unwrap();
    drop(sender);

    let events: Vec<u32> = stream.collect().await;
    assert_eq!(events, vec![1]);
}

#[tokio::test]
async fn test_stream_builder_custom_buffer() {
    let (sender, stream) = StreamBuilder::<String>::new()
        .buffer_size(100)
        .build();

    // Fill buffer partially
    for i in 0..50 {
        sender.send(format!("event-{}", i)).await.unwrap();
    }
    drop(sender);

    let events: Vec<String> = stream.collect().await;
    assert_eq!(events.len(), 50);
}

#[tokio::test]
async fn test_stream_builder_small_buffer() {
    let (sender, stream) = StreamBuilder::<u32>::new()
        .buffer_size(1)
        .build();

    sender.send(42).await.unwrap();
    drop(sender);

    let events: Vec<u32> = stream.collect().await;
    assert_eq!(events, vec![42]);
}

// =============================================================================
// EventSender Tests
// =============================================================================

#[tokio::test]
async fn test_sender_send_success() {
    let (sender, mut stream) = create_stream::<String>();

    let result = sender.send("test".to_string()).await;
    assert!(result.is_ok());
    drop(sender);

    let event = stream.next().await;
    assert_eq!(event, Some("test".to_string()));
}

#[tokio::test]
async fn test_sender_try_send_success() {
    let (sender, _stream) = create_stream::<String>();

    let result = sender.try_send("test".to_string());
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_sender_clone() {
    let (sender1, stream) = create_stream::<u32>();
    let sender2 = sender1.clone();

    sender1.send(1).await.unwrap();
    sender2.send(2).await.unwrap();

    drop(sender1);
    drop(sender2);

    let events: Vec<u32> = stream.collect().await;
    assert_eq!(events.len(), 2);
    assert!(events.contains(&1));
    assert!(events.contains(&2));
}

#[tokio::test]
async fn test_sender_multiple_clones() {
    let (sender, stream) = create_stream::<u32>();
    let senders: Vec<_> = (0..5).map(|_| sender.clone()).collect();
    drop(sender);

    for (i, s) in senders.into_iter().enumerate() {
        s.send(i as u32).await.unwrap();
    }

    let events: Vec<u32> = stream.collect().await;
    assert_eq!(events.len(), 5);
}

#[tokio::test]
async fn test_sender_closed_stream() {
    let (sender, stream) = create_stream::<String>();
    drop(stream);

    // Sending to closed stream should fail
    let result = sender.send("test".to_string()).await;
    assert!(result.is_err());
}

// =============================================================================
// Stream Consumption Tests
// =============================================================================

#[tokio::test]
async fn test_stream_collect() {
    let (sender, stream) = create_stream::<i32>();

    sender.send(1).await.unwrap();
    sender.send(2).await.unwrap();
    sender.send(3).await.unwrap();
    drop(sender);

    let events: Vec<i32> = stream.collect().await;
    assert_eq!(events, vec![1, 2, 3]);
}

#[tokio::test]
async fn test_stream_filter() {
    let (sender, stream) = create_stream::<i32>();

    for i in 0..10 {
        sender.send(i).await.unwrap();
    }
    drop(sender);

    let even: Vec<i32> = stream.filter(|x| std::future::ready(*x % 2 == 0)).collect().await;
    assert_eq!(even, vec![0, 2, 4, 6, 8]);
}

#[tokio::test]
async fn test_stream_map() {
    let (sender, stream) = create_stream::<i32>();

    sender.send(1).await.unwrap();
    sender.send(2).await.unwrap();
    sender.send(3).await.unwrap();
    drop(sender);

    let doubled: Vec<i32> = stream.map(|x| x * 2).collect().await;
    assert_eq!(doubled, vec![2, 4, 6]);
}

#[tokio::test]
async fn test_stream_take() {
    let (sender, stream) = create_stream::<u32>();

    for i in 0..100 {
        sender.send(i).await.unwrap();
    }
    drop(sender);

    let first_five: Vec<u32> = stream.take(5).collect().await;
    assert_eq!(first_five, vec![0, 1, 2, 3, 4]);
}

// =============================================================================
// Concurrent Usage Tests
// =============================================================================

#[tokio::test]
async fn test_concurrent_senders() {
    let (sender, stream) = create_stream::<u32>();
    let counter = Arc::new(AtomicU32::new(0));

    let handles: Vec<_> = (0..10)
        .map(|_| {
            let s = sender.clone();
            let c = Arc::clone(&counter);
            tokio::spawn(async move {
                let val = c.fetch_add(1, Ordering::SeqCst);
                s.send(val).await.unwrap();
            })
        })
        .collect();

    drop(sender);

    for h in handles {
        h.await.unwrap();
    }

    let events: Vec<u32> = stream.collect().await;
    assert_eq!(events.len(), 10);
}

#[tokio::test]
async fn test_stream_with_delay() {
    let (sender, stream) = create_stream::<u32>();

    tokio::spawn(async move {
        for i in 0..5 {
            tokio::time::sleep(Duration::from_millis(10)).await;
            sender.send(i).await.unwrap();
        }
    });

    let start = std::time::Instant::now();
    let events: Vec<u32> = stream.collect().await;
    let elapsed = start.elapsed();

    assert_eq!(events.len(), 5);
    assert!(elapsed >= Duration::from_millis(40)); // At least 5 * 10ms
}

// =============================================================================
// Complex Event Tests
// =============================================================================

#[tokio::test]
async fn test_stream_complex_events() {
    let (sender, stream) = create_stream::<TestEvent>();

    sender.send(TestEvent::Start).await.unwrap();
    sender.send(TestEvent::Progress(25)).await.unwrap();
    sender.send(TestEvent::Progress(50)).await.unwrap();
    sender.send(TestEvent::Progress(75)).await.unwrap();
    sender.send(TestEvent::Data("result".to_string())).await.unwrap();
    sender.send(TestEvent::Complete).await.unwrap();
    drop(sender);

    let events: Vec<TestEvent> = stream.collect().await;
    assert_eq!(events.len(), 6);
    assert_eq!(events[0], TestEvent::Start);
    assert_eq!(events[5], TestEvent::Complete);
}

#[tokio::test]
async fn test_stream_struct_events() {
    let (sender, stream) = create_stream::<SimpleEvent>();

    for i in 0..3 {
        sender
            .send(SimpleEvent {
                id: i,
                message: format!("Event {}", i),
            })
            .await
            .unwrap();
    }
    drop(sender);

    let events: Vec<SimpleEvent> = stream.collect().await;
    assert_eq!(events.len(), 3);
    assert_eq!(events[0].id, 0);
    assert_eq!(events[2].message, "Event 2");
}

// =============================================================================
// Edge Cases
// =============================================================================

#[tokio::test]
async fn test_stream_empty_string_events() {
    let (sender, stream) = create_stream::<String>();

    sender.send(String::new()).await.unwrap();
    sender.send("".to_string()).await.unwrap();
    drop(sender);

    let events: Vec<String> = stream.collect().await;
    assert_eq!(events.len(), 2);
    assert!(events[0].is_empty());
    assert!(events[1].is_empty());
}

#[tokio::test]
async fn test_stream_large_events() {
    let (sender, stream) = create_stream::<String>();

    let large_string = "x".repeat(100_000);
    sender.send(large_string.clone()).await.unwrap();
    drop(sender);

    let events: Vec<String> = stream.collect().await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].len(), 100_000);
}

#[tokio::test]
async fn test_stream_many_events() {
    let (sender, stream) = create_stream::<u32>();

    for i in 0..10_000 {
        sender.send(i).await.unwrap();
    }
    drop(sender);

    let events: Vec<u32> = stream.collect().await;
    assert_eq!(events.len(), 10_000);
}

#[tokio::test]
async fn test_stream_unicode_events() {
    let (sender, stream) = create_stream::<String>();

    sender.send("Hello 世界".to_string()).await.unwrap();
    sender.send("🎉🎊🎈".to_string()).await.unwrap();
    sender.send("مرحبا".to_string()).await.unwrap();
    drop(sender);

    let events: Vec<String> = stream.collect().await;
    assert_eq!(events.len(), 3);
    assert!(events[0].contains("世界"));
    assert!(events[1].contains("🎉"));
}

// =============================================================================
// Workflow Tests
// =============================================================================

#[tokio::test]
async fn test_processing_workflow() {
    let (sender, stream) = create_stream::<TestEvent>();

    // Simulate a processing workflow
    tokio::spawn(async move {
        sender.send(TestEvent::Start).await.unwrap();
        
        for i in (0..=100).step_by(10) {
            tokio::time::sleep(Duration::from_millis(1)).await;
            sender.send(TestEvent::Progress(i)).await.unwrap();
        }
        
        sender.send(TestEvent::Data("final result".to_string())).await.unwrap();
        sender.send(TestEvent::Complete).await.unwrap();
    });

    let events: Vec<TestEvent> = stream.collect().await;

    // Start + 11 progress + Data + Complete = 14
    assert!(events.len() >= 13);
    assert_eq!(events.first(), Some(&TestEvent::Start));
    assert_eq!(events.last(), Some(&TestEvent::Complete));
}

#[tokio::test]
async fn test_error_in_workflow() {
    let (sender, stream) = create_stream::<TestEvent>();

    tokio::spawn(async move {
        sender.send(TestEvent::Start).await.unwrap();
        sender.send(TestEvent::Progress(50)).await.unwrap();
        sender.send(TestEvent::Error("Something went wrong".to_string())).await.unwrap();
    });

    let events: Vec<TestEvent> = stream.collect().await;
    assert_eq!(events.len(), 3);

    // Filter for errors
    let errors: Vec<&TestEvent> = events
        .iter()
        .filter(|e| matches!(e, TestEvent::Error(_)))
        .collect();
    assert_eq!(errors.len(), 1);
}
