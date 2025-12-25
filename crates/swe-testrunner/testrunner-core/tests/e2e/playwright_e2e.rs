//! E2E tests that actually run Playwright
//!
//! These tests require:
//! - Node.js installed
//! - npm install run in the fixture directory
//!
//! Run with: cargo test -p testrunner-core --test e2e_tests -- --ignored

use futures::StreamExt;
use std::path::PathBuf;
use std::process::Command;
use testrunner_api::TestExecutor;
use testrunner_common::{TestConfig, TestEvent};
use testrunner_core::{DefaultTestExecutor, PlaywrightProvider, ProviderRegistry};

fn get_fixture_path(fixture_name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(fixture_name)
}

/// Ensure npm dependencies are installed in fixture
fn ensure_npm_installed(fixture_path: &PathBuf) -> bool {
    let node_modules = fixture_path.join("node_modules");
    if node_modules.exists() {
        return true;
    }

    // Try to install
    let status = Command::new("npm")
        .arg("install")
        .current_dir(fixture_path)
        .status();

    match status {
        Ok(s) => s.success(),
        Err(_) => false,
    }
}

/// E2E test: Actually run Playwright tests and verify completion
#[tokio::test]
#[ignore = "Requires npm install - run with: cargo test -p testrunner-core --test e2e_tests -- --ignored"]
async fn e2e_run_playwright_test_to_completion() {
    let fixture_path = get_fixture_path("playwright-project");

    // Ensure dependencies installed
    if !ensure_npm_installed(&fixture_path) {
        eprintln!("Skipping E2E test: npm install failed");
        return;
    }

    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    let executor = DefaultTestExecutor::new(registry);

    let config = TestConfig {
        reporter: Some("json".to_string()),
        workers: Some(1),
        headed: Some(false),
        browser: None,
        timeout: Some(30000),
        retries: None,
        grep: None,
        project: None,
        update_snapshots: None,
        ui: None,
        debug: None,
    };

    let result = executor.run(&fixture_path, config, None).await;
    assert!(result.is_ok(), "Failed to start test run: {:?}", result.err());

    let (run_id, mut stream) = result.unwrap();
    assert!(run_id > 0, "Run ID should be positive");

    let mut output_events = 0;
    let mut complete_event = None;

    // Collect events with timeout
    let timeout = tokio::time::Duration::from_secs(60);
    let start = tokio::time::Instant::now();

    while start.elapsed() < timeout {
        tokio::select! {
            event = stream.next() => {
                match event {
                    Some(TestEvent::Output(output)) => {
                        output_events += 1;
                        println!("[OUTPUT] {}", output.line);
                    }
                    Some(TestEvent::Progress(status)) => {
                        println!("[PROGRESS] passed={}, failed={}", status.passed, status.failed);
                    }
                    Some(TestEvent::Complete(status)) => {
                        println!("[COMPLETE] passed={}, failed={}, status={}",
                            status.passed, status.failed, status.status);
                        complete_event = Some(status);
                        break;
                    }
                    None => break,
                }
            }
            _ = tokio::time::sleep(tokio::time::Duration::from_millis(100)) => {}
        }
    }

    // Verify we received events
    assert!(output_events > 0, "Should receive output events");
    assert!(complete_event.is_some(), "Should receive complete event");

    let status = complete_event.unwrap();
    assert_eq!(status.status, "completed", "Status should be 'completed'");
    assert!(status.passed >= 1, "Should have at least 1 passed test");
    assert_eq!(status.failed, 0, "Should have 0 failed tests");
}

/// E2E test: Verify cancellation stops a running test
#[tokio::test]
#[ignore = "Requires npm install - run with: cargo test -p testrunner-core --test e2e_tests -- --ignored"]
async fn e2e_cancel_running_test() {
    let fixture_path = get_fixture_path("playwright-project");

    if !ensure_npm_installed(&fixture_path) {
        eprintln!("Skipping E2E test: npm install failed");
        return;
    }

    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    let executor = DefaultTestExecutor::new(registry);

    // Use slower config to give time to cancel
    let config = TestConfig {
        reporter: None,
        workers: Some(1),
        headed: None,
        browser: None,
        timeout: Some(60000),
        retries: None,
        grep: None,
        project: None,
        update_snapshots: None,
        ui: None,
        debug: None,
    };

    let result = executor.run(&fixture_path, config, None).await;
    assert!(result.is_ok());

    let (run_id, mut stream) = result.unwrap();

    // Wait for first output then cancel
    if let Some(_) = stream.next().await {
        let cancel_result = executor.cancel(run_id).await;
        assert!(cancel_result.is_ok(), "Cancel should succeed");

        // Verify status is cancelled
        let status = executor.status(run_id).await.unwrap();
        assert!(status.is_some());
        assert_eq!(status.unwrap().status, "cancelled");
    }
}

/// E2E test: Run specific test file
#[tokio::test]
#[ignore = "Requires npm install - run with: cargo test -p testrunner-core --test e2e_tests -- --ignored"]
async fn e2e_run_specific_test_file() {
    let fixture_path = get_fixture_path("playwright-project");

    if !ensure_npm_installed(&fixture_path) {
        eprintln!("Skipping E2E test: npm install failed");
        return;
    }

    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    let executor = DefaultTestExecutor::new(registry);

    let config = TestConfig {
        reporter: Some("json".to_string()),
        workers: Some(1),
        headed: None,
        browser: None,
        timeout: None,
        retries: None,
        grep: None,
        project: None,
        update_snapshots: None,
        ui: None,
        debug: None,
    };

    // Run specific file
    let test_files = Some(vec!["tests/example.spec.ts".to_string()]);

    let result = executor.run(&fixture_path, config, test_files).await;
    assert!(result.is_ok());

    let (_run_id, mut stream) = result.unwrap();

    let mut complete_event = None;
    while let Some(event) = stream.next().await {
        if let TestEvent::Complete(status) = event {
            complete_event = Some(status);
            break;
        }
    }

    assert!(complete_event.is_some(), "Should complete");
    assert!(complete_event.unwrap().passed >= 1, "Should pass");
}
