use std::path::PathBuf;
use testrunner_core::{PlaywrightProvider, ProviderRegistry, ProviderRegistryExt};
use testrunner_common::TestRunnerError;

fn get_fixture_path(fixture_name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(fixture_name)
}

#[tokio::test]
async fn test_registry_new_is_empty() {
    let registry = ProviderRegistry::new();
    let project_path = get_fixture_path("playwright-project");

    // Empty registry should not find any provider
    let provider = registry.find_provider(&project_path);
    assert!(provider.is_none(), "Empty registry should not find any provider");
}

#[tokio::test]
async fn test_registry_register_and_find() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));

    let project_path = get_fixture_path("playwright-project");
    let provider = registry.find_provider(&project_path);

    assert!(provider.is_some(), "Registry should find registered provider");
}

#[tokio::test]
async fn test_registry_detect_with_registered_provider() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));

    let project_path = get_fixture_path("playwright-project");
    let result = registry.detect(&project_path).await;

    assert!(result.is_ok());
    let detection = result.unwrap();
    assert!(detection.is_configured);
}

#[tokio::test]
async fn test_registry_detect_with_empty_registry() {
    let registry = ProviderRegistry::new();
    let project_path = get_fixture_path("playwright-project");

    let result = registry.detect(&project_path).await;

    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), TestRunnerError::NotDetected));
}

#[tokio::test]
async fn test_registry_detect_unsupported_project() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));

    let project_path = get_fixture_path("no-tests-project");
    let result = registry.detect(&project_path).await;

    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), TestRunnerError::NotDetected));
}

#[tokio::test]
async fn test_registry_list_tests_with_registered_provider() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));

    let project_path = get_fixture_path("playwright-project");
    let result = registry.list_tests(&project_path).await;

    assert!(result.is_ok());
    let test_files = result.unwrap();
    assert!(!test_files.is_empty());
}

#[tokio::test]
async fn test_registry_list_tests_with_empty_registry() {
    let registry = ProviderRegistry::new();
    let project_path = get_fixture_path("playwright-project");

    let result = registry.list_tests(&project_path).await;

    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), TestRunnerError::NotDetected));
}

#[tokio::test]
async fn test_registry_list_tests_unsupported_project() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));

    let project_path = get_fixture_path("no-tests-project");
    let result = registry.list_tests(&project_path).await;

    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), TestRunnerError::NotDetected));
}

#[tokio::test]
async fn test_registry_find_provider_returns_none_for_unsupported() {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));

    let project_path = get_fixture_path("no-tests-project");
    let provider = registry.find_provider(&project_path);

    assert!(provider.is_none(), "Should return None for unsupported project");
}

#[tokio::test]
async fn test_registry_multiple_providers_same_type() {
    let mut registry = ProviderRegistry::new();

    // Register multiple instances of the same provider type
    registry.register(Box::new(PlaywrightProvider::new()));
    registry.register(Box::new(PlaywrightProvider::new()));

    let project_path = get_fixture_path("playwright-project");
    let provider = registry.find_provider(&project_path);

    // Should still find a provider (the first matching one)
    assert!(provider.is_some(), "Should find provider even with duplicates");
}
