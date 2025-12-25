use std::path::PathBuf;
use testrunner_api::TestDetector;
use testrunner_core::{DefaultTestExecutor, PlaywrightProvider, ProviderRegistry};
use testrunner_common::TestRunnerError;

fn get_fixture_path(fixture_name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(fixture_name)
}

#[tokio::test]
async fn test_detect_finds_playwright_config() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    let executor = DefaultTestExecutor::new(registry);

    let project_path = get_fixture_path("playwright-project");
    let result = executor.detect(&project_path).await;

    assert!(result.is_ok());
    let detection = result.unwrap();
    assert!(detection.detected);
    assert!(detection.config_path.is_some());
    assert!(detection.package_json_has_dep);
}

#[tokio::test]
async fn test_detect_returns_false_for_no_tests_project() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    let executor = DefaultTestExecutor::new(registry);

    let project_path = get_fixture_path("no-tests-project");
    let result = executor.detect(&project_path).await;

    // Should return NotDetected error since no test framework is configured
    assert!(result.is_err());
}

#[tokio::test]
async fn test_list_tests_finds_spec_files() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    let executor = DefaultTestExecutor::new(registry);

    let project_path = get_fixture_path("playwright-project");
    let result = executor.list_tests(&project_path).await;

    assert!(result.is_ok());
    let test_files = result.unwrap();
    assert!(!test_files.is_empty());

    // Should find example.spec.ts
    let has_spec_file = test_files.iter().any(|f| f.name == "example.spec.ts");
    assert!(has_spec_file, "Should find example.spec.ts in test files");
}

#[tokio::test]
async fn test_list_tests_returns_empty_for_no_tests_project() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    let executor = DefaultTestExecutor::new(registry);

    let project_path = get_fixture_path("no-tests-project");
    let result = executor.list_tests(&project_path).await;

    // Should return error since framework is not detected
    assert!(result.is_err());
}

#[tokio::test]
async fn test_detect_with_empty_registry() {
    let registry = ProviderRegistry::new();
    let executor = DefaultTestExecutor::new(registry);

    let project_path = get_fixture_path("playwright-project");
    let result = executor.detect(&project_path).await;

    // Should return NotDetected error when registry is empty
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), TestRunnerError::NotDetected));
}

#[tokio::test]
async fn test_list_tests_with_empty_registry() {
    let registry = ProviderRegistry::new();
    let executor = DefaultTestExecutor::new(registry);

    let project_path = get_fixture_path("playwright-project");
    let result = executor.list_tests(&project_path).await;

    // Should return NotDetected error when registry is empty
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), TestRunnerError::NotDetected));
}

#[tokio::test]
async fn test_detect_with_nonexistent_path() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    let executor = DefaultTestExecutor::new(registry);

    let nonexistent_path = PathBuf::from("/nonexistent/path/to/project");
    let result = executor.detect(&nonexistent_path).await;

    // Should return NotDetected error for nonexistent path
    assert!(result.is_err());
}

#[tokio::test]
async fn test_list_tests_filters_by_extension() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    let executor = DefaultTestExecutor::new(registry);

    let project_path = get_fixture_path("playwright-project");
    let result = executor.list_tests(&project_path).await;

    assert!(result.is_ok());
    let test_files = result.unwrap();

    // Verify all files have valid test extensions
    for file in &test_files {
        let has_valid_extension = file.name.ends_with(".spec.ts")
            || file.name.ends_with(".spec.js")
            || file.name.ends_with(".test.ts")
            || file.name.ends_with(".test.js");
        assert!(has_valid_extension, "File {} should have a valid test extension", file.name);
    }
}
