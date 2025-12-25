//! Integration tests for LocalPtyEnvironment
//!
//! Tests verify PTY session lifecycle, I/O operations, resize, and error handling.

use futures::StreamExt;
use std::time::Duration;
use terminal_common::{
    EnvironmentConfig, LocalPtyConfig, ShellConfig, TerminalEvent, TerminalSize,
};
use terminal_core::LocalPtyEnvironment;
use terminal_spi::{ExecutionEnvironment, SessionHandle};
use tokio::time::timeout;

// =============================================================================
// Helper Functions
// =============================================================================

/// Create a default test LocalPtyEnvironment
fn create_test_environment() -> LocalPtyEnvironment {
    LocalPtyEnvironment::new()
}

/// Create environment with custom working directory
fn create_test_environment_with_cwd(cwd: std::path::PathBuf) -> LocalPtyEnvironment {
    let config = LocalPtyConfig::new().with_cwd(cwd);
    LocalPtyEnvironment::with_config(config)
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
// Spawn Tests
// =============================================================================

#[tokio::test]
async fn test_spawn_creates_session() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let env = create_test_environment();
    let shell = ShellConfig::default();
    let size = default_size();

    let result = env.spawn(&shell, size).await;
    assert!(result.is_ok(), "Should successfully spawn session");

    let handle = result.unwrap();
    assert!(handle.0 > 0, "Handle ID should be positive");

    // Clean up
    let _ = env.close(handle).await;
}

#[tokio::test]
async fn test_spawn_with_custom_working_directory() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let cwd = temp_dir.path().to_path_buf();

    let env = create_test_environment_with_cwd(cwd.clone());
    let shell = ShellConfig::default();
    let size = default_size();

    let result = env.spawn(&shell, size).await;
    assert!(result.is_ok(), "Should spawn with custom cwd");

    let handle = result.unwrap();
    let _ = env.close(handle).await;
}

#[tokio::test]
async fn test_spawn_multiple_sessions() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let env = create_test_environment();
    let shell = ShellConfig::default();
    let size = default_size();

    // Spawn multiple sessions
    let handle1 = env.spawn(&shell, size).await.expect("Failed to spawn session 1");
    let handle2 = env.spawn(&shell, size).await.expect("Failed to spawn session 2");
    let handle3 = env.spawn(&shell, size).await.expect("Failed to spawn session 3");

    // Verify unique handles
    assert_ne!(handle1.0, handle2.0, "Handles should be unique");
    assert_ne!(handle2.0, handle3.0, "Handles should be unique");
    assert_ne!(handle1.0, handle3.0, "Handles should be unique");

    // Clean up
    let _ = env.close(handle1).await;
    let _ = env.close(handle2).await;
    let _ = env.close(handle3).await;
}

#[tokio::test]
async fn test_spawn_with_custom_shell_binary() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    // Try to find nu binary
    let nu_path = which::which("nu").ok();
    if nu_path.is_none() {
        eprintln!("Skipping test: nu binary not found in PATH");
        return;
    }

    let env = create_test_environment();
    let shell = ShellConfig::with_binary(nu_path.unwrap());
    let size = default_size();

    let result = env.spawn(&shell, size).await;
    assert!(result.is_ok(), "Should spawn with custom binary path");

    let handle = result.unwrap();
    let _ = env.close(handle).await;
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

    let env = create_test_environment();
    let shell = ShellConfig::default();
    let handle = env
        .spawn(&shell, default_size())
        .await
        .expect("Failed to spawn");

    // Give PTY time to initialize
    tokio::time::sleep(Duration::from_millis(300)).await;

    // Write a simple command
    let result = env.write(handle, b"echo 'test'\r").await;
    assert!(result.is_ok(), "Should successfully write to session");

    let _ = env.close(handle).await;
}

#[tokio::test]
async fn test_write_multiple_commands() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let env = create_test_environment();
    let shell = ShellConfig::default();
    let handle = env
        .spawn(&shell, default_size())
        .await
        .expect("Failed to spawn");

    tokio::time::sleep(Duration::from_millis(300)).await;

    // Write multiple commands
    let commands = vec![
        b"let x = 5\r".to_vec(),
        b"let y = 10\r".to_vec(),
        b"echo ($x + $y)\r".to_vec(),
    ];

    for cmd in commands {
        let result = env.write(handle, &cmd).await;
        assert!(result.is_ok(), "Should write command successfully");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    let _ = env.close(handle).await;
}

#[tokio::test]
async fn test_write_to_invalid_session() {
    let env = create_test_environment();
    let invalid_handle = SessionHandle::new(9999);

    let result = env.write(invalid_handle, b"test").await;
    assert!(result.is_err(), "Should fail to write to invalid session");

    if let Err(e) = result {
        let error_msg = format!("{}", e);
        assert!(
            error_msg.contains("not found") || error_msg.contains("Session"),
            "Error should indicate session not found"
        );
    }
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

    let env = create_test_environment();
    let shell = ShellConfig::default();
    let handle = env
        .spawn(&shell, default_size())
        .await
        .expect("Failed to spawn");

    tokio::time::sleep(Duration::from_millis(300)).await;

    // Get event stream
    let mut stream = env.event_stream(handle);

    // Write a command
    env.write(handle, b"echo 'hello world'\r")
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

    let _ = env.close(handle).await;
}

#[tokio::test]
async fn test_event_stream_for_invalid_session() {
    let env = create_test_environment();
    let invalid_handle = SessionHandle::new(9999);

    let mut stream = env.event_stream(invalid_handle);

    // Should return empty stream
    let result = timeout(Duration::from_millis(500), stream.next()).await;
    assert!(result.is_err() || result.unwrap().is_none(), "Invalid session should produce empty stream");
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

    let env = create_test_environment();
    let shell = ShellConfig::default();
    let handle = env
        .spawn(&shell, default_size())
        .await
        .expect("Failed to spawn");

    tokio::time::sleep(Duration::from_millis(300)).await;

    // Resize to new dimensions
    let new_size = TerminalSize::new(50, 120);
    let result = env.resize(handle, new_size).await;
    assert!(result.is_ok(), "Should successfully resize session");

    let _ = env.close(handle).await;
}

#[tokio::test]
async fn test_resize_multiple_times() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let env = create_test_environment();
    let shell = ShellConfig::default();
    let handle = env
        .spawn(&shell, default_size())
        .await
        .expect("Failed to spawn");

    tokio::time::sleep(Duration::from_millis(300)).await;

    // Resize multiple times
    let sizes = vec![
        TerminalSize::new(30, 100),
        TerminalSize::new(40, 110),
        TerminalSize::new(50, 120),
    ];

    for size in sizes {
        let result = env.resize(handle, size).await;
        assert!(result.is_ok(), "Should resize successfully");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let _ = env.close(handle).await;
}

#[tokio::test]
async fn test_resize_invalid_session() {
    let env = create_test_environment();
    let invalid_handle = SessionHandle::new(9999);
    let size = TerminalSize::new(24, 80);

    let result = env.resize(invalid_handle, size).await;
    assert!(result.is_err(), "Should fail to resize invalid session");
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

    let env = create_test_environment();
    let shell = ShellConfig::default();
    let handle = env
        .spawn(&shell, default_size())
        .await
        .expect("Failed to spawn");

    let result = env.close(handle).await;
    assert!(result.is_ok(), "Should successfully close session");
}

#[tokio::test]
async fn test_close_already_closed_session() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let env = create_test_environment();
    let shell = ShellConfig::default();
    let handle = env
        .spawn(&shell, default_size())
        .await
        .expect("Failed to spawn");

    // Close once
    env.close(handle).await.expect("First close failed");

    // Close again - should succeed (idempotent)
    let result = env.close(handle).await;
    assert!(result.is_ok(), "Closing already closed session should be ok");
}

#[tokio::test]
async fn test_close_invalid_session() {
    let env = create_test_environment();
    let invalid_handle = SessionHandle::new(9999);

    // Closing non-existent session should succeed (idempotent behavior)
    let result = env.close(invalid_handle).await;
    assert!(result.is_ok(), "Closing invalid session should be ok");
}

#[tokio::test]
async fn test_is_active_after_spawn() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let env = create_test_environment();
    let shell = ShellConfig::default();
    let handle = env
        .spawn(&shell, default_size())
        .await
        .expect("Failed to spawn");

    let is_active = env.is_active(handle).await;
    assert!(is_active, "Session should be active after spawn");

    let _ = env.close(handle).await;
}

#[tokio::test]
async fn test_is_active_after_close() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let env = create_test_environment();
    let shell = ShellConfig::default();
    let handle = env
        .spawn(&shell, default_size())
        .await
        .expect("Failed to spawn");

    env.close(handle).await.expect("Failed to close");

    let is_active = env.is_active(handle).await;
    assert!(!is_active, "Session should not be active after close");
}

#[tokio::test]
async fn test_is_active_for_invalid_session() {
    let env = create_test_environment();
    let invalid_handle = SessionHandle::new(9999);

    let is_active = env.is_active(invalid_handle).await;
    assert!(!is_active, "Invalid session should not be active");
}

// =============================================================================
// Provider Trait Tests
// =============================================================================

#[test]
fn test_provider_name() {
    let env = create_test_environment();
    use rustratify::Provider;

    assert_eq!(env.name(), "local-pty", "Provider name should be 'local-pty'");
}

#[test]
fn test_provider_as_any() {
    let env = create_test_environment();
    use rustratify::Provider;

    let any_ref = env.as_any();
    assert!(
        any_ref.downcast_ref::<LocalPtyEnvironment>().is_some(),
        "Should be able to downcast to LocalPtyEnvironment"
    );
}

#[test]
fn test_environment_config() {
    let env = create_test_environment();

    let config = env.config();
    match config {
        EnvironmentConfig::LocalPty(_) => {
            // Expected
        }
        _ => panic!("Config should be LocalPty variant"),
    }
}

// =============================================================================
// Stress and Edge Case Tests
// =============================================================================

#[tokio::test]
async fn test_rapid_spawn_and_close() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let env = create_test_environment();
    let shell = ShellConfig::default();

    // Rapidly spawn and close sessions
    for _ in 0..5 {
        let handle = env
            .spawn(&shell, default_size())
            .await
            .expect("Failed to spawn");

        // Immediate close
        env.close(handle).await.expect("Failed to close");
    }
}

#[tokio::test]
async fn test_concurrent_writes_to_same_session() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let env = create_test_environment();
    let shell = ShellConfig::default();
    let handle = env
        .spawn(&shell, default_size())
        .await
        .expect("Failed to spawn");

    tokio::time::sleep(Duration::from_millis(300)).await;

    // Concurrent writes
    let mut tasks = vec![];
    for i in 0..5 {
        let env_clone = &env;
        let cmd = format!("echo 'test{}'\r", i);
        tasks.push(async move {
            env_clone.write(handle, cmd.as_bytes()).await
        });
    }

    let results = futures::future::join_all(tasks).await;

    // All writes should succeed
    for result in results {
        assert!(result.is_ok(), "Concurrent writes should succeed");
    }

    let _ = env.close(handle).await;
}

#[tokio::test]
async fn test_write_empty_data() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let env = create_test_environment();
    let shell = ShellConfig::default();
    let handle = env
        .spawn(&shell, default_size())
        .await
        .expect("Failed to spawn");

    tokio::time::sleep(Duration::from_millis(300)).await;

    // Write empty data - should succeed
    let result = env.write(handle, b"").await;
    assert!(result.is_ok(), "Writing empty data should succeed");

    let _ = env.close(handle).await;
}

#[tokio::test]
async fn test_resize_to_minimum_size() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let env = create_test_environment();
    let shell = ShellConfig::default();
    let handle = env
        .spawn(&shell, default_size())
        .await
        .expect("Failed to spawn");

    tokio::time::sleep(Duration::from_millis(300)).await;

    // Resize to very small size
    let tiny_size = TerminalSize::new(1, 1);
    let result = env.resize(handle, tiny_size).await;
    assert!(result.is_ok(), "Should handle minimum size");

    let _ = env.close(handle).await;
}

#[tokio::test]
async fn test_resize_to_large_size() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let env = create_test_environment();
    let shell = ShellConfig::default();
    let handle = env
        .spawn(&shell, default_size())
        .await
        .expect("Failed to spawn");

    tokio::time::sleep(Duration::from_millis(300)).await;

    // Resize to very large size
    let large_size = TerminalSize::new(999, 999);
    let result = env.resize(handle, large_size).await;
    assert!(result.is_ok(), "Should handle large size");

    let _ = env.close(handle).await;
}

/// Stress test for concurrent sessions with event streams.
///
/// This test verifies that the spawn_blocking fix prevents tokio thread starvation
/// when multiple sessions are reading from PTYs concurrently. Before the fix,
/// blocking I/O in event_stream would exhaust tokio worker threads, causing timeouts.
#[tokio::test]
async fn test_concurrent_sessions_no_thread_starvation() {
    if !is_nushell_available() {
        eprintln!("Skipping test: Nushell not available");
        return;
    }

    let env = std::sync::Arc::new(create_test_environment());
    let shell = ShellConfig::default();
    let session_count = 10; // Enough to exhaust default tokio threads without spawn_blocking

    // Spawn all sessions
    let mut handles = Vec::new();
    for _ in 0..session_count {
        let handle = env
            .spawn(&shell, default_size())
            .await
            .expect("Failed to spawn session");
        handles.push(handle);
    }

    // Give PTYs time to initialize
    tokio::time::sleep(Duration::from_millis(500)).await;

    // Create concurrent tasks that write and read from each session
    let mut tasks = Vec::new();
    for (i, &handle) in handles.iter().enumerate() {
        let env_clone = env.clone();
        tasks.push(tokio::spawn(async move {
            // Get event stream
            let mut stream = env_clone.event_stream(handle);

            // Write a command
            let cmd = format!("echo 'session{}'\r", i);
            env_clone
                .write(handle, cmd.as_bytes())
                .await
                .expect("Write failed");

            // Try to receive output (with timeout)
            let mut received = false;
            for _ in 0..30 {
                match timeout(Duration::from_millis(200), stream.next()).await {
                    Ok(Some(TerminalEvent::Output(output))) => {
                        if !output.data.is_empty() {
                            received = true;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            received
        }));
    }

    // Wait for all tasks with a generous timeout
    // Without spawn_blocking, this would timeout due to thread starvation
    let results = timeout(Duration::from_secs(30), futures::future::join_all(tasks))
        .await
        .expect("Test timed out - possible thread starvation");

    // Count successful receives
    let success_count = results
        .into_iter()
        .filter(|r| r.as_ref().map(|&v| v).unwrap_or(false))
        .count();

    // At least 50% should succeed (some may miss output due to timing)
    assert!(
        success_count >= session_count / 2,
        "Expected at least {} sessions to receive output, got {}",
        session_count / 2,
        success_count
    );

    // Clean up
    for handle in handles {
        let _ = env.close(handle).await;
    }
}
