//! Async Streams Example
//!
//! Demonstrates using EventStream for event-driven async operations.

use futures::StreamExt;
use rustratify::prelude::*;
use std::time::Duration;
use tokio::time::sleep;

/// Events that can be emitted during processing
#[derive(Debug, Clone)]
enum ProcessEvent {
    Started { file: String },
    Progress { file: String, percent: u8 },
    Completed { file: String, lines: usize },
    Failed { file: String, error: String },
}

/// Simulates file processing with event streaming
async fn process_files(files: Vec<String>, sender: EventSender<ProcessEvent>) {
    for file in files {
        // Send start event
        let _ = sender
            .send(ProcessEvent::Started { file: file.clone() })
            .await;

        // Simulate processing with progress updates
        for progress in [25, 50, 75, 100] {
            sleep(Duration::from_millis(200)).await;
            let _ = sender
                .send(ProcessEvent::Progress {
                    file: file.clone(),
                    percent: progress,
                })
                .await;
        }

        // Send completion
        let _ = sender
            .send(ProcessEvent::Completed {
                file: file.clone(),
                lines: 150, // Simulated line count
            })
            .await;
    }
}

#[tokio::main]
async fn main() {
    println!("=== Async Streams Example ===\n");

    // Create an event stream with default buffer
    let (sender, mut stream) = create_stream::<ProcessEvent>();

    println!("✓ Created event stream");
    println!("  Buffer capacity: {}\n", sender.capacity());

    // Spawn processing task
    let files = vec![
        "main.rs".to_string(),
        "lib.rs".to_string(),
        "config.rs".to_string(),
    ];

    let processor = tokio::spawn(async move {
        process_files(files, sender).await;
    });

    // Consume events from the stream
    println!("Processing files...\n");

    while let Some(event) = stream.next().await {
        match event {
            ProcessEvent::Started { file } => {
                println!("📄 Started: {}", file);
            }
            ProcessEvent::Progress { file, percent } => {
                print!("   {} - {}%", file, percent);
                if percent == 100 {
                    println!(" ✓");
                } else {
                    println!();
                }
            }
            ProcessEvent::Completed { file, lines } => {
                println!("✅ Completed: {} ({} lines)\n", file, lines);
            }
            ProcessEvent::Failed { file, error } => {
                println!("❌ Failed: {} - {}\n", file, error);
            }
        }
    }

    // Wait for processor to finish
    processor.await.unwrap();

    println!("=== Stream Builder Example ===\n");

    // Create stream with custom buffer size
    let (sender2, mut stream2) = StreamBuilder::<String>::new().buffer_size(50).build();

    println!("✓ Created stream with custom buffer");
    println!("  Buffer capacity: {}\n", sender2.capacity());

    // Demonstrate sender cloning for multiple producers
    let sender2_clone = sender2.clone();

    tokio::spawn(async move {
        sender2
            .send("Message from producer 1".to_string())
            .await
            .ok();
    });

    tokio::spawn(async move {
        sender2_clone
            .send("Message from producer 2".to_string())
            .await
            .ok();
    });

    // Small delay to ensure messages are sent
    sleep(Duration::from_millis(100)).await;

    // Collect messages (with timeout since we don't close the channel)
    tokio::select! {
        _ = async {
            while let Some(msg) = stream2.next().await {
                println!("Received: {}", msg);
            }
        } => {}
        _ = sleep(Duration::from_millis(500)) => {
            println!("\n✓ Stream demonstration complete");
        }
    }
}
