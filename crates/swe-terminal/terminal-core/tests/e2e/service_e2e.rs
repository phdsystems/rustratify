//! Integration tests for DefaultTerminalService
//!
//! Tests verify service operations: create_session, write, event_stream,
//! resize, close, list, and error handling.

use futures::StreamExt;
use std::sync::Arc;
use std::time::Duration;
use terminal_api::TerminalService;
use terminal_common::{
    EnvironmentConfig, LocalPtyConfig, SessionId, ShellConfig, TerminalConfig, TerminalEvent,
    TerminalSize,
};
use terminal_core::{DefaultTerminalService, EnvironmentRegistry, LocalPtyEnvironment};
use tokio::time::timeout;

// =============================================================================
// Helper Functions
// =============================================================================

/// Create a default test service
fn create_test_service() -> DefaultTerminalService {
    DefaultTerminalService::new()
}

/// Create a service with custom registry
fn create_test_service_with_registry(registry: EnvironmentRegistry) -> DefaultTerminalService {
    DefaultTerminalService::with_registry(registry)
}

/// Default terminal configuration for tests
fn default_config() -> TerminalConfig {
    TerminalConfig::default()
}

/// Default terminal size for tests
fn default_size() -> TerminalSize {
    TerminalSize::new(24, 80)
}

/// Check if Nushell is available (skip tests if not)
fn is_nushell_available() -> bool {
    std::env::var("NUSHELL_BUNDLED_PATH").is_ok()
        || which::which("nu").is_ok()
        || std::process::Command::new("nu")
            .arg("--version")
            .output()
            .is_ok()
}

// =============================================================================
// Service Creation Tests
// =============================================================================

#[test]
fn test_service_creation() {
    let _service = create_test_service();
    // If we get here without panic, service was created successfully
}

#[test]
fn test_service_default() {
    let _service = DefaultTerminalService::default();
    // Should work the same as new()
}

#[test]
fn test_service_with_custom_registry() {
    let mut registry = EnvironmentRegistry::new();
    registry.register(Arc::new(LocalPtyEnvironment::new()));

    let _service = create_test_service_with_registry(registry);
}

// =============================================================================
// Create Session Tests
// =============================================================================

#[tokio::test]
async fn test_create_session() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let service = create_test_service();
    let config = default_config();
    let size = default_size();

    let result = service.create_session(config, size).await;
    assert!(result.is_ok(), "Should successfully create session");

    let session_id = result.unwrap();
    assert!(session_id.as_u32() > 0, "Session ID should be positive");

    // Clean up
    let _ = service.close(session_id).await;
}

#[tokio::test]
async fn test_create_session_with_custom_working_directory() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let service = create_test_service();
    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let cwd = temp_dir.path().to_path_buf();

    let config = TerminalConfig {
        shell: ShellConfig::default(),
        environment: EnvironmentConfig::LocalPty(LocalPtyConfig::new().with_cwd(cwd)),
    };

    let result = service.create_session(config, default_size()).await;
    assert!(result.is_ok(), "Should create session with custom cwd");

    let session_id = result.unwrap();
    let _ = service.close(session_id).await;
}

#[tokio::test]
async fn test_create_multiple_sessions() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let service = create_test_service();
    let config = default_config();
    let size = default_size();

    // Create multiple sessions
    let session1 = service
        .create_session(config.clone(), size)
        .await
        .expect("Failed to create session 1");
    let session2 = service
        .create_session(config.clone(), size)
        .await
        .expect("Failed to create session 2");
    let session3 = service
        .create_session(config, size)
        .await
        .expect("Failed to create session 3");

    // Verify unique session IDs
    assert_ne!(session1, session2, "Session IDs should be unique");
    assert_ne!(session2, session3, "Session IDs should be unique");
    assert_ne!(session1, session3, "Session IDs should be unique");

    // Clean up
    let _ = service.close(session1).await;
    let _ = service.close(session2).await;
    let _ = service.close(session3).await;
}

#[tokio::test]
async fn test_create_session_with_unsupported_environment() {
    let registry = EnvironmentRegistry::new();
    // Empty registry - no environments registered
    let service = create_test_service_with_registry(registry);

    let config = default_config();
    let size = default_size();

    let result = service.create_session(config, size).await;
    assert!(result.is_err(), "Should fail with no environment registered");

    if let Err(e) = result {
        let error_msg = format!("{}", e);
        assert!(
            error_msg.contains("environment") || error_msg.contains("registered"),
            "Error should mention missing environment"
        );
    }
}

// =============================================================================
// Write Tests
// =============================================================================

#[tokio::test]
async fn test_write_to_session() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let service = create_test_service();
    let session_id = service
        .create_session(default_config(), default_size())
        .await
        .expect("Failed to create session");

    tokio::time::sleep(Duration::from_millis(300)).await;

    let result = service.write(session_id, b"echo 'test'\r").await;
    assert!(result.is_ok(), "Should successfully write to session");

    let _ = service.close(session_id).await;
}

#[tokio::test]
async fn test_write_to_invalid_session() {
    let service = create_test_service();
    let invalid_id = SessionId::new(9999);

    let result = service.write(invalid_id, b"test").await;
    assert!(result.is_err(), "Should fail to write to invalid session");

    if let Err(e) = result {
        let error_msg = format!("{}", e);
        assert!(
            error_msg.contains("not found") || error_msg.contains("9999"),
            "Error should indicate session not found"
        );
    }
}

#[tokio::test]
async fn test_write_after_close() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let service = create_test_service();
    let session_id = service
        .create_session(default_config(), default_size())
        .await
        .expect("Failed to create session");

    service.close(session_id).await.expect("Failed to close");

    let result = service.write(session_id, b"test").await;
    assert!(result.is_err(), "Should fail to write to closed session");
}

// =============================================================================
// Event Stream Tests
// =============================================================================

#[tokio::test]
async fn test_event_stream_receives_output() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let service = create_test_service();
    let session_id = service
        .create_session(default_config(), default_size())
        .await
        .expect("Failed to create session");

    tokio::time::sleep(Duration::from_millis(300)).await;

    // Get event stream
    let stream_result = service.event_stream(session_id);
    assert!(stream_result.is_ok(), "Should get event stream");

    let mut stream = stream_result.unwrap();

    // Write a command
    service
        .write(session_id, b"echo 'hello world'\r")
        .await
        .expect("Failed to write");

    // Try to read events with timeout
    let mut received_output = false;
    let stream_timeout = timeout(Duration::from_secs(5), async {
        for _ in 0..20 {
            if let Some(event) = stream.next().await {
                match event {
                    TerminalEvent::Output(output) => {
                        if !output.data.is_empty() {
                            received_output = true;
                            break;
                        }
                    }
                    _ => {}
                }
            }
        }
    });

    let _ = stream_timeout.await;
    assert!(received_output, "Should receive output from event stream");

    let _ = service.close(session_id).await;
}

#[tokio::test]
async fn test_event_stream_for_invalid_session() {
    let service = create_test_service();
    let invalid_id = SessionId::new(9999);

    let result = service.event_stream(invalid_id);
    assert!(result.is_err(), "Should fail to get stream for invalid session");
}

// =============================================================================
// Resize Tests
// =============================================================================

#[tokio::test]
async fn test_resize_session() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let service = create_test_service();
    let session_id = service
        .create_session(default_config(), default_size())
        .await
        .expect("Failed to create session");

    tokio::time::sleep(Duration::from_millis(300)).await;

    let new_size = TerminalSize::new(50, 120);
    let result = service.resize(session_id, new_size).await;
    assert!(result.is_ok(), "Should successfully resize session");

    let _ = service.close(session_id).await;
}

#[tokio::test]
async fn test_resize_invalid_session() {
    let service = create_test_service();
    let invalid_id = SessionId::new(9999);
    let size = TerminalSize::new(24, 80);

    let result = service.resize(invalid_id, size).await;
    assert!(result.is_err(), "Should fail to resize invalid session");
}

#[tokio::test]
async fn test_resize_after_close() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let service = create_test_service();
    let session_id = service
        .create_session(default_config(), default_size())
        .await
        .expect("Failed to create session");

    service.close(session_id).await.expect("Failed to close");

    let result = service.resize(session_id, default_size()).await;
    assert!(result.is_err(), "Should fail to resize closed session");
}

// =============================================================================
// Close Tests
// =============================================================================

#[tokio::test]
async fn test_close_session() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let service = create_test_service();
    let session_id = service
        .create_session(default_config(), default_size())
        .await
        .expect("Failed to create session");

    let result = service.close(session_id).await;
    assert!(result.is_ok(), "Should successfully close session");
}

#[tokio::test]
async fn test_close_invalid_session() {
    let service = create_test_service();
    let invalid_id = SessionId::new(9999);

    let result = service.close(invalid_id).await;
    assert!(result.is_err(), "Should fail to close invalid session");
}

#[tokio::test]
async fn test_close_already_closed_session() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let service = create_test_service();
    let session_id = service
        .create_session(default_config(), default_size())
        .await
        .expect("Failed to create session");

    service.close(session_id).await.expect("First close failed");

    let result = service.close(session_id).await;
    assert!(result.is_err(), "Should fail to close already closed session");
}

// =============================================================================
// List Tests
// =============================================================================

#[tokio::test]
async fn test_list_empty() {
    let service = create_test_service();
    let _list = service.list();
    // May have sessions from other tests, list should be valid (no assertion needed)
}

#[tokio::test]
async fn test_list_sessions() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let service = create_test_service();
    let initial_count = service.list().len();

    // Create sessions
    let session1 = service
        .create_session(default_config(), default_size())
        .await
        .expect("Failed to create session 1");
    let session2 = service
        .create_session(default_config(), default_size())
        .await
        .expect("Failed to create session 2");

    let list = service.list();
    assert_eq!(
        list.len(),
        initial_count + 2,
        "Should have 2 more sessions"
    );

    // Verify session IDs are in the list
    let session_ids: Vec<SessionId> = list.iter().map(|info| info.id).collect();
    assert!(
        session_ids.contains(&session1),
        "List should contain session 1"
    );
    assert!(
        session_ids.contains(&session2),
        "List should contain session 2"
    );

    // Verify terminal info structure
    for info in &list {
        assert!(info.id.as_u32() > 0, "Session ID should be positive");
        assert!(!info.title.is_empty(), "Title should not be empty");
        assert!(
            info.title.contains("Terminal"),
            "Title should contain 'Terminal'"
        );
    }

    // Clean up
    let _ = service.close(session1).await;
    let _ = service.close(session2).await;

    let final_list = service.list();
    assert_eq!(
        final_list.len(),
        initial_count,
        "Sessions should be removed after close"
    );
}

// =============================================================================
// Get Tests
// =============================================================================

#[tokio::test]
async fn test_get_existing_session() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let service = create_test_service();
    let session_id = service
        .create_session(default_config(), default_size())
        .await
        .expect("Failed to create session");

    let info = service.get(session_id);
    assert!(info.is_some(), "Should get info for existing session");

    let info = info.unwrap();
    assert_eq!(info.id, session_id, "Session ID should match");
    assert!(!info.title.is_empty(), "Title should not be empty");

    let _ = service.close(session_id).await;
}

#[tokio::test]
async fn test_get_invalid_session() {
    let service = create_test_service();
    let invalid_id = SessionId::new(9999);

    let info = service.get(invalid_id);
    assert!(info.is_none(), "Should return None for invalid session");
}

#[tokio::test]
async fn test_get_after_close() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let service = create_test_service();
    let session_id = service
        .create_session(default_config(), default_size())
        .await
        .expect("Failed to create session");

    service.close(session_id).await.expect("Failed to close");

    let info = service.get(session_id);
    assert!(info.is_none(), "Should return None for closed session");
}

// =============================================================================
// Is Active Tests
// =============================================================================

#[tokio::test]
async fn test_is_active_for_active_session() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let service = create_test_service();
    let session_id = service
        .create_session(default_config(), default_size())
        .await
        .expect("Failed to create session");

    let is_active = service.is_active(session_id);
    assert!(is_active, "Active session should return true");

    let _ = service.close(session_id).await;
}

#[tokio::test]
async fn test_is_active_for_invalid_session() {
    let service = create_test_service();
    let invalid_id = SessionId::new(9999);

    let is_active = service.is_active(invalid_id);
    assert!(!is_active, "Invalid session should return false");
}

#[tokio::test]
async fn test_is_active_after_close() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let service = create_test_service();
    let session_id = service
        .create_session(default_config(), default_size())
        .await
        .expect("Failed to create session");

    service.close(session_id).await.expect("Failed to close");

    let is_active = service.is_active(session_id);
    assert!(!is_active, "Closed session should return false");
}

// =============================================================================
// Concurrent Operations Tests
// =============================================================================

#[tokio::test]
async fn test_concurrent_session_creation() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let service = Arc::new(create_test_service());

    // Create sessions concurrently
    let mut tasks = vec![];
    for _ in 0..5 {
        let service_clone = service.clone();
        tasks.push(tokio::spawn(async move {
            service_clone
                .create_session(default_config(), default_size())
                .await
        }));
    }

    let results = futures::future::join_all(tasks).await;

    let mut session_ids = vec![];
    for result in results {
        let session_id = result.expect("Task failed").expect("Failed to create session");
        session_ids.push(session_id);
    }

    // Verify all session IDs are unique
    let unique_count = session_ids.iter().collect::<std::collections::HashSet<_>>().len();
    assert_eq!(unique_count, session_ids.len(), "All session IDs should be unique");

    // Clean up
    for session_id in session_ids {
        let _ = service.close(session_id).await;
    }
}

#[tokio::test]
async fn test_concurrent_writes_to_different_sessions() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let service = Arc::new(create_test_service());

    // Create multiple sessions
    let session1 = service
        .create_session(default_config(), default_size())
        .await
        .expect("Failed to create session 1");
    let session2 = service
        .create_session(default_config(), default_size())
        .await
        .expect("Failed to create session 2");

    tokio::time::sleep(Duration::from_millis(300)).await;

    // Write to both sessions concurrently
    let service1 = service.clone();
    let service2 = service.clone();

    let write1 = tokio::spawn(async move {
        service1.write(session1, b"echo 'test1'\r").await
    });

    let write2 = tokio::spawn(async move {
        service2.write(session2, b"echo 'test2'\r").await
    });

    let (result1, result2) = tokio::join!(write1, write2);

    assert!(result1.expect("Task failed").is_ok(), "Write 1 should succeed");
    assert!(result2.expect("Task failed").is_ok(), "Write 2 should succeed");

    // Clean up
    let _ = service.close(session1).await;
    let _ = service.close(session2).await;
}

// =============================================================================
// Environment Registry Integration Tests
// =============================================================================

#[tokio::test]
async fn test_register_additional_environment() {
    let mut service = DefaultTerminalService::new();

    // Register an additional environment
    let local_pty = Arc::new(LocalPtyEnvironment::new());
    service.register_environment(local_pty);

    // Should still be able to create sessions
    if is_nushell_available() {
        let result = service.create_session(default_config(), default_size()).await;
        assert!(result.is_ok(), "Should create session after registering environment");

        let session_id = result.unwrap();
        let _ = service.close(session_id).await;
    }
}

// =============================================================================
// Error Handling Tests
// =============================================================================

#[tokio::test]
async fn test_error_handling_for_all_operations() {
    let service = create_test_service();
    let invalid_id = SessionId::new(9999);

    // All operations on invalid session should fail gracefully
    let write_result = service.write(invalid_id, b"test").await;
    assert!(write_result.is_err());

    let stream_result = service.event_stream(invalid_id);
    assert!(stream_result.is_err());

    let resize_result = service.resize(invalid_id, default_size()).await;
    assert!(resize_result.is_err());

    let close_result = service.close(invalid_id).await;
    assert!(close_result.is_err());

    let get_result = service.get(invalid_id);
    assert!(get_result.is_none());

    let is_active = service.is_active(invalid_id);
    assert!(!is_active);
}
