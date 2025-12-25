use futures::StreamExt;
use std::path::PathBuf;
use testrunner_api::TestExecutor;
use testrunner_common::TestConfig;
use testrunner_core::{DefaultTestExecutor, PlaywrightProvider, ProviderRegistry};

fn get_fixture_path(fixture_name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(fixture_name)
}

#[tokio::test]
async fn test_executor_run_returns_stream() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    let executor = DefaultTestExecutor::new(registry);

    let project_path = get_fixture_path("playwright-project");
    let config = TestConfig {
        reporter: None,
        workers: None,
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

    let result = executor.run(&project_path, config, None).await;
    assert!(result.is_ok());

    let (run_id, mut stream) = result.unwrap();
    assert!(run_id > 0);

    // Verify we can receive events from the stream
    let mut event_count = 0;
    while let Some(_event) = stream.next().await {
        event_count += 1;
    }
    assert!(event_count > 0, "Should receive at least one event from stream");
}

#[tokio::test]
async fn test_cancel_stops_running_test() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    let executor = DefaultTestExecutor::new(registry);

    let project_path = get_fixture_path("playwright-project");
    let config = TestConfig {
        reporter: None,
        workers: None,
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

    let result = executor.run(&project_path, config, None).await;
    assert!(result.is_ok());

    let (run_id, _stream) = result.unwrap();

    // Cancel the test
    let cancel_result = executor.cancel(run_id).await;
    assert!(cancel_result.is_ok());

    // After cancel, status should exist with "cancelled" state
    let status_result = executor.status(run_id).await;
    assert!(status_result.is_ok());
    let status = status_result.unwrap();
    assert!(status.is_some(), "Status should still exist after cancel");
    assert_eq!(status.unwrap().status, "cancelled", "Status should be 'cancelled'");
}

#[tokio::test]
async fn test_status_returns_correct_state() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    let executor = DefaultTestExecutor::new(registry);

    let project_path = get_fixture_path("playwright-project");
    let config = TestConfig {
        reporter: None,
        workers: None,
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

    let result = executor.run(&project_path, config, None).await;
    assert!(result.is_ok());

    let (run_id, _stream) = result.unwrap();

    // Check status immediately after starting
    let status_result = executor.status(run_id).await;
    assert!(status_result.is_ok());
    assert!(status_result.unwrap().is_some(), "Status should exist for running test");
}

#[tokio::test]
async fn test_status_returns_none_for_nonexistent_run() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    let executor = DefaultTestExecutor::new(registry);

    let nonexistent_run_id = 99999;
    let status_result = executor.status(nonexistent_run_id).await;

    assert!(status_result.is_ok());
    assert!(status_result.unwrap().is_none(), "Status should be None for nonexistent run_id");
}

#[tokio::test]
async fn test_multiple_concurrent_runs() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    let executor = DefaultTestExecutor::new(registry);

    let project_path = get_fixture_path("playwright-project");
    let config = TestConfig {
        reporter: None,
        workers: None,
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

    // Start two test runs concurrently
    let result1 = executor.run(&project_path, config.clone(), None).await;
    let result2 = executor.run(&project_path, config.clone(), None).await;

    assert!(result1.is_ok());
    assert!(result2.is_ok());

    let (run_id1, _stream1) = result1.unwrap();
    let (run_id2, _stream2) = result2.unwrap();

    // Run IDs should be different
    assert_ne!(run_id1, run_id2, "Concurrent runs should have different IDs");

    // Both should have status
    let status1 = executor.status(run_id1).await.unwrap();
    let status2 = executor.status(run_id2).await.unwrap();

    assert!(status1.is_some(), "First run should have status");
    assert!(status2.is_some(), "Second run should have status");
}

#[tokio::test]
async fn test_cancel_nonexistent_run() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    let executor = DefaultTestExecutor::new(registry);

    let nonexistent_run_id = 99999;
    let cancel_result = executor.cancel(nonexistent_run_id).await;

    // Cancel should succeed even for nonexistent run (idempotent)
    assert!(cancel_result.is_ok(), "Cancel should not fail for nonexistent run_id");
}

#[tokio::test]
async fn test_run_with_specific_test_files() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    let executor = DefaultTestExecutor::new(registry);

    let project_path = get_fixture_path("playwright-project");
    let config = TestConfig {
        reporter: None,
        workers: None,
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

    // Run specific test file
    let test_files = Some(vec!["tests/example.spec.ts".to_string()]);
    let result = executor.run(&project_path, config, test_files).await;

    assert!(result.is_ok());
    let (run_id, _stream) = result.unwrap();
    assert!(run_id > 0);
}

#[tokio::test]
async fn test_run_with_config_options() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    let executor = DefaultTestExecutor::new(registry);

    let project_path = get_fixture_path("playwright-project");
    let config = TestConfig {
        reporter: Some("list".to_string()),
        workers: Some(1),
        headed: Some(false),
        browser: Some("chromium".to_string()),
        timeout: Some(30000),
        retries: Some(2),
        grep: None,
        project: None,
        update_snapshots: None,
        ui: None,
        debug: None,
    };

    let result = executor.run(&project_path, config, None).await;

    assert!(result.is_ok(), "Run with config options should succeed");
    let (run_id, _stream) = result.unwrap();
    assert!(run_id > 0);
}
