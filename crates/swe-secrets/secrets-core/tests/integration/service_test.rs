//! Integration tests for DefaultSecretService

use secrets_core::{DefaultSecretService, EnvSecretProvider, SecretKey, SecretService};
use std::sync::Arc;

// =============================================================================
// Service Creation Tests
// =============================================================================

#[tokio::test]
async fn test_service_creation() {
    let service = DefaultSecretService::new();
    assert!(service.providers().is_empty());
}

#[tokio::test]
async fn test_service_default() {
    let service = DefaultSecretService::default();
    assert!(service.providers().is_empty());
}

#[tokio::test]
async fn test_service_add_provider() {
    let service = DefaultSecretService::new();
    service.add_provider(Arc::new(EnvSecretProvider::new())).await;
    // Provider was added (we can't easily verify count without exposing internals)
}

// =============================================================================
// Service Get Tests
// =============================================================================

#[tokio::test]
async fn test_service_get_existing() {
    std::env::set_var("TEST_SERVICE_GET", "service_value");

    let service = DefaultSecretService::new();
    service.add_provider(Arc::new(EnvSecretProvider::new())).await;

    let secret = service.get("TEST_SERVICE_GET").await;
    assert!(secret.is_ok());
    assert_eq!(secret.unwrap().value.expose(), "service_value");

    std::env::remove_var("TEST_SERVICE_GET");
}

#[tokio::test]
async fn test_service_get_nonexistent() {
    let service = DefaultSecretService::new();
    service.add_provider(Arc::new(EnvSecretProvider::new())).await;

    let secret = service.get("NONEXISTENT_KEY_99999").await;
    assert!(secret.is_err());
}

#[tokio::test]
async fn test_service_get_opt_existing() {
    std::env::set_var("TEST_SERVICE_GET_OPT", "opt_value");

    let service = DefaultSecretService::new();
    service.add_provider(Arc::new(EnvSecretProvider::new())).await;

    let secret = service.get_opt("TEST_SERVICE_GET_OPT").await;
    assert!(secret.is_ok());
    assert!(secret.unwrap().is_some());

    std::env::remove_var("TEST_SERVICE_GET_OPT");
}

#[tokio::test]
async fn test_service_get_opt_nonexistent() {
    let service = DefaultSecretService::new();
    service.add_provider(Arc::new(EnvSecretProvider::new())).await;

    let secret = service.get_opt("NONEXISTENT_KEY_88888").await;
    assert!(secret.is_ok());
    assert!(secret.unwrap().is_none());
}

// =============================================================================
// Service Has Tests
// =============================================================================

#[tokio::test]
async fn test_service_has_existing() {
    std::env::set_var("TEST_SERVICE_HAS", "has_value");

    let service = DefaultSecretService::new();
    service.add_provider(Arc::new(EnvSecretProvider::new())).await;

    assert!(service.has("TEST_SERVICE_HAS").await);

    std::env::remove_var("TEST_SERVICE_HAS");
}

#[tokio::test]
async fn test_service_has_nonexistent() {
    let service = DefaultSecretService::new();
    service.add_provider(Arc::new(EnvSecretProvider::new())).await;

    assert!(!service.has("NONEXISTENT_KEY_77777").await);
}

// =============================================================================
// Service Get Many Tests
// =============================================================================

#[tokio::test]
async fn test_service_get_many() {
    std::env::set_var("TEST_MANY_1", "value1");
    std::env::set_var("TEST_MANY_2", "value2");

    let service = DefaultSecretService::new();
    service.add_provider(Arc::new(EnvSecretProvider::new())).await;

    let keys = vec![
        SecretKey::new("TEST_MANY_1"),
        SecretKey::new("TEST_MANY_2"),
        SecretKey::new("NONEXISTENT"),
    ];

    let secrets = service.get_many(&keys).await;
    assert!(secrets.is_ok());

    let secrets = secrets.unwrap();
    assert_eq!(secrets.len(), 2);
    assert!(secrets.contains_key(&SecretKey::new("TEST_MANY_1")));
    assert!(secrets.contains_key(&SecretKey::new("TEST_MANY_2")));
    assert!(!secrets.contains_key(&SecretKey::new("NONEXISTENT")));

    std::env::remove_var("TEST_MANY_1");
    std::env::remove_var("TEST_MANY_2");
}

// =============================================================================
// Service Validate Tests
// =============================================================================

#[tokio::test]
async fn test_service_validate_all_present() {
    std::env::set_var("TEST_VALIDATE_A", "value_a");
    std::env::set_var("TEST_VALIDATE_B", "value_b");

    let service = DefaultSecretService::new();
    service.add_provider(Arc::new(EnvSecretProvider::new())).await;

    let result = service.validate(&[
        SecretKey::new("TEST_VALIDATE_A"),
        SecretKey::new("TEST_VALIDATE_B"),
    ]).await;

    assert!(result.is_ok());

    std::env::remove_var("TEST_VALIDATE_A");
    std::env::remove_var("TEST_VALIDATE_B");
}

#[tokio::test]
async fn test_service_validate_missing() {
    std::env::set_var("TEST_VALIDATE_C", "value_c");

    let service = DefaultSecretService::new();
    service.add_provider(Arc::new(EnvSecretProvider::new())).await;

    let result = service.validate(&[
        SecretKey::new("TEST_VALIDATE_C"),
        SecretKey::new("MISSING_KEY"),
    ]).await;

    assert!(result.is_err());

    std::env::remove_var("TEST_VALIDATE_C");
}

// =============================================================================
// Service Refresh Tests
// =============================================================================

#[tokio::test]
async fn test_service_refresh() {
    let service = DefaultSecretService::new();
    service.add_provider(Arc::new(EnvSecretProvider::new())).await;

    // Refresh should succeed
    let result = service.refresh().await;
    assert!(result.is_ok());
}

// =============================================================================
// Provider Priority Tests
// =============================================================================

#[tokio::test]
async fn test_provider_priority_ordering() {
    // Create two providers with different prefixes
    std::env::set_var("HIGH_PRIORITY_KEY", "high");
    std::env::set_var("APP_HIGH_PRIORITY_KEY", "low");

    let service = DefaultSecretService::new();

    // Add providers - env provider has priority 200
    let env_provider = EnvSecretProvider::new();
    let prefixed_provider = EnvSecretProvider::with_prefix("APP_");

    service.add_provider(Arc::new(env_provider)).await;
    service.add_provider(Arc::new(prefixed_provider)).await;

    // Both providers have same priority (200), so first added wins
    let secret = service.get("HIGH_PRIORITY_KEY").await;
    assert!(secret.is_ok());
    // Should get "high" from the first provider
    assert_eq!(secret.unwrap().value.expose(), "high");

    std::env::remove_var("HIGH_PRIORITY_KEY");
    std::env::remove_var("APP_HIGH_PRIORITY_KEY");
}

// =============================================================================
// Generic Secret Access Tests
// =============================================================================

#[tokio::test]
async fn test_generic_secret_access() {
    // LLM keys are now defined by consumers, not by the secrets module
    // This demonstrates how any key can be used generically
    std::env::set_var("OPENAI_API_KEY", "sk-test-openai");
    std::env::set_var("ANTHROPIC_API_KEY", "sk-ant-test");

    let service = DefaultSecretService::new();
    service.add_provider(Arc::new(EnvSecretProvider::new())).await;

    // Keys are just strings - consumers define their own constants
    let openai = service.get("OPENAI_API_KEY").await;
    assert!(openai.is_ok());
    assert_eq!(openai.unwrap().value.expose(), "sk-test-openai");

    let anthropic = service.get("ANTHROPIC_API_KEY").await;
    assert!(anthropic.is_ok());
    assert_eq!(anthropic.unwrap().value.expose(), "sk-ant-test");

    std::env::remove_var("OPENAI_API_KEY");
    std::env::remove_var("ANTHROPIC_API_KEY");
}
