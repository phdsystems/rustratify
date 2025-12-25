//! Integration tests for error handling scenarios
//!
//! Tests verify that all components handle errors gracefully and provide
//! meaningful error messages.

use std::sync::Arc;
use terminal_api::TerminalService;
use terminal_common::{
    EnvironmentError, SessionId, ShellConfig, TerminalConfig,
    TerminalError, TerminalSize,
};
use terminal_core::{DefaultTerminalService, EnvironmentRegistry, LocalPtyEnvironment};
use terminal_spi::{ExecutionEnvironment, SessionHandle};

// =============================================================================
// Helper Functions
// =============================================================================

fn default_size() -> TerminalSize {
    TerminalSize::new(24, 80)
}

// =============================================================================
// EnvironmentError Tests
// =============================================================================

#[test]
fn test_environment_error_pty() {
    let error = EnvironmentError::Pty("Test PTY error".to_string());
    let error_msg = format!("{}", error);

    assert!(error_msg.contains("PTY"), "Error should mention PTY");
    assert!(error_msg.contains("Test PTY error"), "Error should contain message");
}

#[test]
fn test_environment_error_ssh() {
    let error = EnvironmentError::Ssh("Test SSH error".to_string());
    let error_msg = format!("{}", error);

    assert!(error_msg.contains("SSH"), "Error should mention SSH");
}

#[test]
fn test_environment_error_container() {
    let error = EnvironmentError::Container("Test container error".to_string());
    let error_msg = format!("{}", error);

    assert!(error_msg.contains("container"), "Error should mention container");
}

#[test]
fn test_environment_error_not_supported() {
    let error = EnvironmentError::NotSupported("Test environment".to_string());
    let error_msg = format!("{}", error);

    assert!(error_msg.contains("not supported"), "Error should mention not supported");
}

#[test]
fn test_environment_error_connection() {
    let error = EnvironmentError::Connection("Failed to connect".to_string());
    let error_msg = format!("{}", error);

    assert!(error_msg.contains("connection"), "Error should mention connection");
}

#[test]
fn test_environment_error_authentication() {
    let error = EnvironmentError::Authentication("Auth failed".to_string());
    let error_msg = format!("{}", error);

    assert!(error_msg.contains("authentication"), "Error should mention authentication");
}

// =============================================================================
// TerminalError Tests
// =============================================================================

#[test]
fn test_terminal_error_session_not_found() {
    let session_id = SessionId::new(123);
    let error = TerminalError::SessionNotFound(session_id);
    let error_msg = format!("{}", error);

    assert!(error_msg.contains("not found"), "Error should mention not found");
    assert!(error_msg.contains("123"), "Error should contain session ID");
}

#[test]
fn test_terminal_error_shell_not_found() {
    let error = TerminalError::ShellNotFound("/path/to/shell".to_string());
    let error_msg = format!("{}", error);

    assert!(error_msg.contains("shell"), "Error should mention shell");
    assert!(error_msg.contains("not found"), "Error should mention not found");
}

#[test]
fn test_terminal_error_session_creation() {
    let error = TerminalError::SessionCreation("Failed to spawn".to_string());
    let error_msg = format!("{}", error);

    assert!(error_msg.contains("create session"), "Error should mention session creation");
}

#[test]
fn test_terminal_error_environment() {
    let env_error = EnvironmentError::Pty("PTY failed".to_string());
    let error = TerminalError::Environment(env_error);
    let error_msg = format!("{}", error);

    assert!(error_msg.contains("environment"), "Error should mention environment");
}

#[test]
fn test_terminal_error_session_closed() {
    let session_id = SessionId::new(456);
    let error = TerminalError::SessionClosed(session_id);
    let error_msg = format!("{}", error);

    assert!(error_msg.contains("closed"), "Error should mention closed");
    assert!(error_msg.contains("456"), "Error should contain session ID");
}

#[test]
fn test_terminal_error_config() {
    let error = TerminalError::Config("Invalid config".to_string());
    let error_msg = format!("{}", error);

    assert!(error_msg.contains("configuration"), "Error should mention configuration");
}

#[test]
fn test_terminal_error_lock() {
    let error = TerminalError::Lock("Failed to acquire".to_string());
    let error_msg = format!("{}", error);

    assert!(error_msg.contains("lock"), "Error should mention lock");
}

// =============================================================================
// LocalPtyEnvironment Error Handling Tests
// =============================================================================

#[tokio::test]
async fn test_write_to_invalid_pty_session() {
    let env = LocalPtyEnvironment::new();
    let invalid_handle = SessionHandle::new(9999);

    let result = env.write(invalid_handle, b"test").await;

    assert!(result.is_err(), "Should fail to write to invalid session");
    match result {
        Err(EnvironmentError::Pty(msg)) => {
            assert!(
                msg.contains("not found") || msg.contains("Session"),
                "Error should indicate session not found"
            );
        }
        _ => panic!("Expected EnvironmentError::Pty"),
    }
}

#[tokio::test]
async fn test_resize_invalid_pty_session() {
    let env = LocalPtyEnvironment::new();
    let invalid_handle = SessionHandle::new(9999);
    let size = default_size();

    let result = env.resize(invalid_handle, size).await;

    assert!(result.is_err(), "Should fail to resize invalid session");
    match result {
        Err(EnvironmentError::Pty(msg)) => {
            assert!(
                msg.contains("not found") || msg.contains("Session"),
                "Error should indicate session not found"
            );
        }
        _ => panic!("Expected EnvironmentError::Pty"),
    }
}

#[tokio::test]
async fn test_spawn_with_invalid_shell_path() {
    let env = LocalPtyEnvironment::new();
    let shell = ShellConfig::with_binary("/nonexistent/path/to/shell");
    let size = default_size();

    let result = env.spawn(&shell, size).await;

    // Should fail because the shell doesn't exist
    assert!(result.is_err(), "Should fail with invalid shell path");
}

// =============================================================================
// DefaultTerminalService Error Handling Tests
// =============================================================================

#[tokio::test]
async fn test_service_write_to_invalid_session() {
    let service = DefaultTerminalService::new();
    let invalid_id = SessionId::new(9999);

    let result = service.write(invalid_id, b"test").await;

    assert!(result.is_err(), "Should fail to write to invalid session");
    match result {
        Err(TerminalError::SessionNotFound(id)) => {
            assert_eq!(id, invalid_id, "Error should contain correct session ID");
        }
        _ => panic!("Expected TerminalError::SessionNotFound"),
    }
}

#[tokio::test]
async fn test_service_resize_invalid_session() {
    let service = DefaultTerminalService::new();
    let invalid_id = SessionId::new(9999);
    let size = default_size();

    let result = service.resize(invalid_id, size).await;

    assert!(result.is_err(), "Should fail to resize invalid session");
    match result {
        Err(TerminalError::SessionNotFound(id)) => {
            assert_eq!(id, invalid_id, "Error should contain correct session ID");
        }
        _ => panic!("Expected TerminalError::SessionNotFound"),
    }
}

#[tokio::test]
async fn test_service_close_invalid_session() {
    let service = DefaultTerminalService::new();
    let invalid_id = SessionId::new(9999);

    let result = service.close(invalid_id).await;

    assert!(result.is_err(), "Should fail to close invalid session");
    match result {
        Err(TerminalError::SessionNotFound(id)) => {
            assert_eq!(id, invalid_id, "Error should contain correct session ID");
        }
        _ => panic!("Expected TerminalError::SessionNotFound"),
    }
}

#[tokio::test]
async fn test_service_event_stream_invalid_session() {
    let service = DefaultTerminalService::new();
    let invalid_id = SessionId::new(9999);

    let result = service.event_stream(invalid_id);

    assert!(result.is_err(), "Should fail to get stream for invalid session");
    match result {
        Err(TerminalError::SessionNotFound(id)) => {
            assert_eq!(id, invalid_id, "Error should contain correct session ID");
        }
        _ => panic!("Expected TerminalError::SessionNotFound"),
    }
}

#[tokio::test]
async fn test_service_create_session_with_no_environment() {
    let empty_registry = EnvironmentRegistry::new();
    let service = DefaultTerminalService::with_registry(empty_registry);

    let config = TerminalConfig::default();
    let size = default_size();

    let result = service.create_session(config, size).await;

    assert!(result.is_err(), "Should fail when no environment is registered");
    match result {
        Err(TerminalError::Config(msg)) => {
            assert!(
                msg.contains("environment") && msg.contains("registered"),
                "Error should mention missing environment"
            );
        }
        _ => panic!("Expected TerminalError::Config"),
    }
}

// =============================================================================
// Error Message Quality Tests
// =============================================================================

#[tokio::test]
async fn test_error_messages_are_descriptive() {
    let service = DefaultTerminalService::new();
    let invalid_id = SessionId::new(12345);

    // Test that error messages contain useful information
    let write_err = service.write(invalid_id, b"test").await.unwrap_err();
    let write_msg = format!("{}", write_err);
    assert!(
        write_msg.contains("12345"),
        "Error message should contain session ID: {}",
        write_msg
    );

    let resize_err = service.resize(invalid_id, default_size()).await.unwrap_err();
    let resize_msg = format!("{}", resize_err);
    assert!(
        resize_msg.contains("not found") || resize_msg.contains("12345"),
        "Error message should be descriptive: {}",
        resize_msg
    );
}

#[test]
fn test_environment_error_messages_are_clear() {
    let errors = vec![
        EnvironmentError::Pty("Failed to open PTY".to_string()),
        EnvironmentError::Ssh("Connection refused".to_string()),
        EnvironmentError::Container("Container not found".to_string()),
        EnvironmentError::NotSupported("Docker runtime".to_string()),
        EnvironmentError::Connection("Timeout".to_string()),
        EnvironmentError::Authentication("Invalid credentials".to_string()),
    ];

    for error in errors {
        let msg = format!("{}", error);
        assert!(!msg.is_empty(), "Error message should not be empty");
        assert!(msg.len() > 5, "Error message should be descriptive");
    }
}

// =============================================================================
// Error Propagation Tests
// =============================================================================

#[tokio::test]
async fn test_environment_error_converts_to_terminal_error() {
    let env_error = EnvironmentError::Pty("Test error".to_string());
    let terminal_error: TerminalError = env_error.into();

    match terminal_error {
        TerminalError::Environment(_) => {
            // Expected
        }
        _ => panic!("EnvironmentError should convert to TerminalError::Environment"),
    }
}

#[test]
fn test_io_error_converts_to_terminal_error() {
    let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "File not found");
    let terminal_error: TerminalError = io_error.into();

    match terminal_error {
        TerminalError::Io(_) => {
            // Expected
        }
        _ => panic!("io::Error should convert to TerminalError::Io"),
    }
}

// =============================================================================
// Edge Case Error Tests
// =============================================================================

#[tokio::test]
async fn test_write_empty_data_to_invalid_session() {
    let env = LocalPtyEnvironment::new();
    let invalid_handle = SessionHandle::new(9999);

    // Even with empty data, should fail with proper error
    let result = env.write(invalid_handle, b"").await;
    assert!(result.is_err(), "Should fail even with empty data");
}

#[tokio::test]
async fn test_resize_to_zero_size_invalid_session() {
    let env = LocalPtyEnvironment::new();
    let invalid_handle = SessionHandle::new(9999);
    let zero_size = TerminalSize::new(0, 0);

    let result = env.resize(invalid_handle, zero_size).await;
    assert!(result.is_err(), "Should fail to resize invalid session");
}

// =============================================================================
// Concurrent Error Handling Tests
// =============================================================================

#[tokio::test]
async fn test_concurrent_operations_on_invalid_session() {
    let service = Arc::new(DefaultTerminalService::new());
    let invalid_id = SessionId::new(9999);

    // Try multiple concurrent operations on invalid session
    let service1 = service.clone();
    let service2 = service.clone();
    let service3 = service.clone();

    let write_task = tokio::spawn(async move {
        service1.write(invalid_id, b"test").await
    });

    let resize_task = tokio::spawn(async move {
        service2.resize(invalid_id, default_size()).await
    });

    let stream_task = tokio::spawn(async move {
        service3.event_stream(invalid_id)
    });

    let (write_result, resize_result, stream_result): (
        Result<Result<(), TerminalError>, _>,
        Result<Result<(), TerminalError>, _>,
        Result<Result<_, TerminalError>, _>,
    ) = tokio::join!(write_task, resize_task, stream_task);

    // All should fail gracefully
    assert!(write_result.expect("Task failed").is_err(), "Write should fail");
    assert!(resize_result.expect("Task failed").is_err(), "Resize should fail");
    assert!(stream_result.expect("Task failed").is_err(), "Event stream should fail");
}

// =============================================================================
// Recovery Tests
// =============================================================================

#[tokio::test]
async fn test_service_continues_after_error() {
    let service = DefaultTerminalService::new();
    let invalid_id = SessionId::new(9999);

    // Cause an error
    let _ = service.write(invalid_id, b"test").await;

    // Service should still be usable
    let _list = service.list();
    // If we got here without panic, the service is still functional
}

#[tokio::test]
async fn test_environment_continues_after_error() {
    let env = LocalPtyEnvironment::new();
    let invalid_handle = SessionHandle::new(9999);

    // Cause an error
    let _ = env.write(invalid_handle, b"test").await;

    // Environment should still be usable
    use rustratify::Provider;
    assert_eq!(env.name(), "local-pty", "Environment should still be functional");
}

// =============================================================================
// Error Type Verification Tests
// =============================================================================

#[test]
fn test_environment_error_is_send_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<EnvironmentError>();
}

#[test]
fn test_terminal_error_is_send_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<TerminalError>();
}

// =============================================================================
// Debug and Display Tests
// =============================================================================

#[test]
fn test_environment_error_debug() {
    let error = EnvironmentError::Pty("Test".to_string());
    let debug_str = format!("{:?}", error);
    assert!(!debug_str.is_empty(), "Debug output should not be empty");
}

#[test]
fn test_terminal_error_debug() {
    let error = TerminalError::SessionNotFound(SessionId::new(1));
    let debug_str = format!("{:?}", error);
    assert!(!debug_str.is_empty(), "Debug output should not be empty");
}

#[test]
fn test_environment_error_display() {
    let error = EnvironmentError::Pty("Test error".to_string());
    let display_str = format!("{}", error);
    assert!(display_str.contains("PTY"), "Display should be user-friendly");
    assert!(display_str.contains("Test error"), "Display should contain details");
}

#[test]
fn test_terminal_error_display() {
    let error = TerminalError::Config("Bad config".to_string());
    let display_str = format!("{}", error);
    assert!(display_str.contains("configuration"), "Display should be user-friendly");
    assert!(display_str.contains("Bad config"), "Display should contain details");
}

// =============================================================================
// Lock Error Tests
// =============================================================================

#[test]
fn test_lock_error_message() {
    let error = TerminalError::Lock("Failed to acquire session lock".to_string());
    let msg = format!("{}", error);

    assert!(msg.contains("lock"), "Error should mention lock");
    assert!(msg.contains("acquire"), "Error should mention the issue");
}

// =============================================================================
// Session ID Error Tests
// =============================================================================

#[test]
fn test_session_id_in_error_messages() {
    let test_ids = vec![
        SessionId::new(0),
        SessionId::new(1),
        SessionId::new(100),
        SessionId::new(99999),
    ];

    for id in test_ids {
        let error = TerminalError::SessionNotFound(id);
        let msg = format!("{}", error);

        let id_str = format!("{}", id.as_u32());
        assert!(
            msg.contains(&id_str),
            "Error message should contain session ID: {}",
            id_str
        );
    }
}
