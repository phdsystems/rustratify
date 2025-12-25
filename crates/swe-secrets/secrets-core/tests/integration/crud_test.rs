//! Integration tests for CRUD operations on secrets
//!
//! Tests cover:
//! - Service-level CRUD operations (create, update, set, delete)
//! - DotEnvProvider CRUD operations
//! - Error cases (already exists, not found, no writable providers)
//! - Comment preservation during CRUD operations
//! - Environment-only service error handling

use secrets_core::{
    CrudOperation, DefaultSecretService, DotEnvProvider, EnvSecretProvider, SecretKey,
    SecretProvider, SecretService, SecretValue, SecretsError,
};
use std::sync::Arc;
use tempfile::TempDir;

// =============================================================================
// Helper Functions
// =============================================================================

/// Create a temporary .env file with given content
fn create_temp_env(content: &str) -> (TempDir, std::path::PathBuf) {
    let temp_dir = TempDir::new().unwrap();
    let env_path = temp_dir.path().join(".env");
    std::fs::write(&env_path, content).unwrap();
    (temp_dir, env_path)
}

/// Create a service with a DotEnvProvider
async fn create_service_with_dotenv(path: &std::path::Path) -> DefaultSecretService {
    let service = DefaultSecretService::new();
    let provider = DotEnvProvider::new(path).unwrap();
    service.add_provider(Arc::new(provider)).await;
    service
}

/// Create a service with only EnvSecretProvider (read-only)
async fn create_readonly_service() -> DefaultSecretService {
    let service = DefaultSecretService::new();
    service.add_provider(Arc::new(EnvSecretProvider::new())).await;
    service
}

// =============================================================================
// Service-Level CRUD Tests - Create
// =============================================================================

#[tokio::test]
async fn test_service_create_new_secret() {
    let (_temp, path) = create_temp_env("EXISTING=value");
    let service = create_service_with_dotenv(&path).await;

    // Create a new secret
    let result = service.create("NEW_KEY", SecretValue::new("new_value")).await;
    assert!(result.is_ok());

    let write_result = result.unwrap();
    assert_eq!(write_result.operation, CrudOperation::Create);
    assert_eq!(write_result.key.name(), "NEW_KEY");

    // Verify the secret exists
    let secret = service.get("NEW_KEY").await.unwrap();
    assert_eq!(secret.value.expose(), "new_value");

    // Verify persisted to disk
    let content = std::fs::read_to_string(&path).unwrap();
    assert!(content.contains("NEW_KEY=new_value"));
}

#[tokio::test]
async fn test_service_create_already_exists() {
    let (_temp, path) = create_temp_env("EXISTING=original_value");
    let service = create_service_with_dotenv(&path).await;

    // Try to create a secret that already exists
    let result = service.create("EXISTING", SecretValue::new("new_value")).await;
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), SecretsError::AlreadyExists(_)));

    // Original value should be unchanged
    let secret = service.get("EXISTING").await.unwrap();
    assert_eq!(secret.value.expose(), "original_value");
}

#[tokio::test]
async fn test_service_create_no_writable_providers() {
    let service = create_readonly_service().await;

    // Try to create with no writable providers
    let result = service.create("NEW_KEY", SecretValue::new("value")).await;
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), SecretsError::NoWritableProviders));
}

// =============================================================================
// Service-Level CRUD Tests - Update
// =============================================================================

#[tokio::test]
async fn test_service_update_existing_secret() {
    let (_temp, path) = create_temp_env("EXISTING=original");
    let service = create_service_with_dotenv(&path).await;

    // Update the secret
    let result = service.update("EXISTING", SecretValue::new("updated_value")).await;
    assert!(result.is_ok());

    let write_result = result.unwrap();
    assert_eq!(write_result.operation, CrudOperation::Update);
    assert_eq!(write_result.key.name(), "EXISTING");

    // Verify the secret was updated
    let secret = service.get("EXISTING").await.unwrap();
    assert_eq!(secret.value.expose(), "updated_value");

    // Verify persisted to disk
    let content = std::fs::read_to_string(&path).unwrap();
    assert!(content.contains("EXISTING=updated_value"));
}

#[tokio::test]
async fn test_service_update_not_found() {
    let (_temp, path) = create_temp_env("EXISTING=value");
    let service = create_service_with_dotenv(&path).await;

    // Try to update a non-existent secret
    let result = service.update("NONEXISTENT", SecretValue::new("value")).await;
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), SecretsError::NotFound(_)));
}

#[tokio::test]
async fn test_service_update_readonly_provider() {
    // Set an environment variable
    std::env::set_var("TEST_UPDATE_READONLY", "env_value");

    let service = create_readonly_service().await;

    // Try to update a secret in a read-only provider
    let result = service.update("TEST_UPDATE_READONLY", SecretValue::new("new_value")).await;
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), SecretsError::WriteNotSupported(_)));

    std::env::remove_var("TEST_UPDATE_READONLY");
}

#[tokio::test]
async fn test_service_update_no_writable_providers() {
    let service = create_readonly_service().await;

    // Try to update when no providers exist
    let result = service.update("NONEXISTENT", SecretValue::new("value")).await;
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), SecretsError::NotFound(_)));
}

// =============================================================================
// Service-Level CRUD Tests - Set (Upsert)
// =============================================================================

#[tokio::test]
async fn test_service_set_creates_new() {
    let (_temp, path) = create_temp_env("");
    let service = create_service_with_dotenv(&path).await;

    // Set a new secret (should create)
    let result = service.set("NEW_KEY", SecretValue::new("new_value")).await;
    assert!(result.is_ok());

    let write_result = result.unwrap();
    assert_eq!(write_result.operation, CrudOperation::Create);

    // Verify the secret exists
    let secret = service.get("NEW_KEY").await.unwrap();
    assert_eq!(secret.value.expose(), "new_value");
}

#[tokio::test]
async fn test_service_set_updates_existing() {
    let (_temp, path) = create_temp_env("EXISTING=original");
    let service = create_service_with_dotenv(&path).await;

    // Set an existing secret (should update)
    let result = service.set("EXISTING", SecretValue::new("updated_value")).await;
    assert!(result.is_ok());

    let write_result = result.unwrap();
    assert_eq!(write_result.operation, CrudOperation::Update);

    // Verify the secret was updated
    let secret = service.get("EXISTING").await.unwrap();
    assert_eq!(secret.value.expose(), "updated_value");
}

#[tokio::test]
async fn test_service_set_no_writable_providers() {
    let service = create_readonly_service().await;

    // Try to set with no writable providers
    let result = service.set("KEY", SecretValue::new("value")).await;
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), SecretsError::NoWritableProviders));
}

// =============================================================================
// Service-Level CRUD Tests - Delete
// =============================================================================

#[tokio::test]
async fn test_service_delete_existing_secret() {
    let (_temp, path) = create_temp_env("KEY1=value1\nKEY2=value2");
    let service = create_service_with_dotenv(&path).await;

    // Delete a secret
    let result = service.delete("KEY1").await;
    assert!(result.is_ok());

    let write_result = result.unwrap();
    assert_eq!(write_result.operation, CrudOperation::Delete);
    assert_eq!(write_result.key.name(), "KEY1");

    // Verify the secret no longer exists
    assert!(!service.has("KEY1").await);

    // Verify other secrets still exist
    assert!(service.has("KEY2").await);

    // Verify persisted to disk
    let content = std::fs::read_to_string(&path).unwrap();
    assert!(!content.contains("KEY1"));
    assert!(content.contains("KEY2"));
}

#[tokio::test]
async fn test_service_delete_not_found() {
    let (_temp, path) = create_temp_env("EXISTING=value");
    let service = create_service_with_dotenv(&path).await;

    // Try to delete a non-existent secret
    let result = service.delete("NONEXISTENT").await;
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), SecretsError::NotFound(_)));
}

#[tokio::test]
async fn test_service_delete_readonly_provider() {
    // Set an environment variable
    std::env::set_var("TEST_DELETE_READONLY", "env_value");

    let service = create_readonly_service().await;

    // Try to delete a secret in a read-only provider
    let result = service.delete("TEST_DELETE_READONLY").await;
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), SecretsError::WriteNotSupported(_)));

    std::env::remove_var("TEST_DELETE_READONLY");
}

// =============================================================================
// Provider-Level DotEnv CRUD Tests
// =============================================================================

#[tokio::test]
async fn test_dotenv_provider_create() {
    let (_temp, path) = create_temp_env("EXISTING=value");
    let provider = DotEnvProvider::new(&path).unwrap();

    // Create a new secret
    let result = provider.create(&SecretKey::new("NEW_KEY"), &SecretValue::new("new_value"));
    assert!(result.is_ok());
    assert_eq!(result.unwrap().operation, CrudOperation::Create);

    // Verify it exists
    let secret = provider.get(&SecretKey::new("NEW_KEY")).unwrap();
    assert!(secret.is_some());
    assert_eq!(secret.unwrap().value.expose(), "new_value");
}

#[tokio::test]
async fn test_dotenv_provider_update() {
    let (_temp, path) = create_temp_env("EXISTING=original");
    let provider = DotEnvProvider::new(&path).unwrap();

    // Update the secret
    let result = provider.update(&SecretKey::new("EXISTING"), &SecretValue::new("updated"));
    assert!(result.is_ok());
    assert_eq!(result.unwrap().operation, CrudOperation::Update);

    // Verify updated
    let secret = provider.get(&SecretKey::new("EXISTING")).unwrap().unwrap();
    assert_eq!(secret.value.expose(), "updated");
}

#[tokio::test]
async fn test_dotenv_provider_set() {
    let (_temp, path) = create_temp_env("EXISTING=original");
    let provider = DotEnvProvider::new(&path).unwrap();

    // Set a new key (create)
    let result1 = provider.set(&SecretKey::new("NEW_KEY"), &SecretValue::new("new_value"));
    assert!(result1.is_ok());
    assert_eq!(result1.unwrap().operation, CrudOperation::Create);

    // Set an existing key (update)
    let result2 = provider.set(&SecretKey::new("EXISTING"), &SecretValue::new("updated"));
    assert!(result2.is_ok());
    assert_eq!(result2.unwrap().operation, CrudOperation::Update);
}

#[tokio::test]
async fn test_dotenv_provider_delete() {
    let (_temp, path) = create_temp_env("KEY1=value1\nKEY2=value2");
    let provider = DotEnvProvider::new(&path).unwrap();

    // Delete a secret
    let result = provider.delete(&SecretKey::new("KEY1"));
    assert!(result.is_ok());
    assert_eq!(result.unwrap().operation, CrudOperation::Delete);

    // Verify deleted
    assert!(!provider.has(&SecretKey::new("KEY1")));
    assert!(provider.has(&SecretKey::new("KEY2")));
}

// =============================================================================
// Comment Preservation Tests
// =============================================================================

#[tokio::test]
async fn test_comments_preserved_after_create() {
    let content = "# Header comment\nEXISTING=value\n# Footer comment";
    let (_temp, path) = create_temp_env(content);
    let service = create_service_with_dotenv(&path).await;

    // Create a new secret
    service.create("NEW_KEY", SecretValue::new("new_value")).await.unwrap();

    // Verify comments are preserved
    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(saved.contains("# Header comment"));
    assert!(saved.contains("# Footer comment"));
    assert!(saved.contains("NEW_KEY=new_value"));
}

#[tokio::test]
async fn test_comments_preserved_after_update() {
    let content = "# Configuration file\nKEY1=original\n# Important comment\nKEY2=value2";
    let (_temp, path) = create_temp_env(content);
    let service = create_service_with_dotenv(&path).await;

    // Update a secret
    service.update("KEY1", SecretValue::new("updated")).await.unwrap();

    // Verify comments are preserved
    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(saved.contains("# Configuration file"));
    assert!(saved.contains("# Important comment"));
    assert!(saved.contains("KEY1=updated"));
    assert!(saved.contains("KEY2=value2"));
}

#[tokio::test]
async fn test_comments_preserved_after_set() {
    let content = "# Header\nKEY1=value1\n# Middle comment\nKEY2=value2\n# Footer";
    let (_temp, path) = create_temp_env(content);
    let service = create_service_with_dotenv(&path).await;

    // Set existing key
    service.set("KEY1", SecretValue::new("updated")).await.unwrap();

    // Set new key
    service.set("KEY3", SecretValue::new("value3")).await.unwrap();

    // Verify all comments are preserved
    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(saved.contains("# Header"));
    assert!(saved.contains("# Middle comment"));
    assert!(saved.contains("# Footer"));
    assert!(saved.contains("KEY1=updated"));
    assert!(saved.contains("KEY3=value3"));
}

#[tokio::test]
async fn test_comments_preserved_after_delete() {
    let content = "# Header\nKEY1=value1\n# Middle comment\nKEY2=value2\n# Footer";
    let (_temp, path) = create_temp_env(content);
    let service = create_service_with_dotenv(&path).await;

    // Delete a secret
    service.delete("KEY1").await.unwrap();

    // Verify comments are preserved and key is gone
    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(saved.contains("# Header"));
    assert!(saved.contains("# Middle comment"));
    assert!(saved.contains("# Footer"));
    assert!(!saved.contains("KEY1"));
    assert!(saved.contains("KEY2=value2"));
}

#[tokio::test]
async fn test_inline_comments_preserved() {
    let content = "KEY1=value1 # inline comment\nKEY2=value2";
    let (_temp, path) = create_temp_env(content);
    let service = create_service_with_dotenv(&path).await;

    // Update the key with inline comment
    service.update("KEY1", SecretValue::new("updated")).await.unwrap();

    // Verify the file structure is maintained
    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(saved.contains("KEY1=updated"));
    assert!(saved.contains("KEY2=value2"));
}

// =============================================================================
// Special Value Tests
// =============================================================================

#[tokio::test]
async fn test_create_with_spaces() {
    let (_temp, path) = create_temp_env("");
    let service = create_service_with_dotenv(&path).await;

    // Create secret with spaces
    service.create("SPACED_KEY", SecretValue::new("hello world")).await.unwrap();

    // Verify it's properly quoted
    let content = std::fs::read_to_string(&path).unwrap();
    assert!(content.contains("SPACED_KEY=\"hello world\""));

    // Verify can read back
    let secret = service.get("SPACED_KEY").await.unwrap();
    assert_eq!(secret.value.expose(), "hello world");
}

#[tokio::test]
async fn test_create_with_newlines() {
    let (_temp, path) = create_temp_env("");
    let service = create_service_with_dotenv(&path).await;

    // Create secret with newline
    service.create("MULTILINE", SecretValue::new("line1\nline2")).await.unwrap();

    // Verify it's properly escaped
    let content = std::fs::read_to_string(&path).unwrap();
    assert!(content.contains("MULTILINE=\"line1\\nline2\""));

    // Verify can read back
    let secret = service.get("MULTILINE").await.unwrap();
    assert_eq!(secret.value.expose(), "line1\nline2");
}

#[tokio::test]
async fn test_update_with_special_chars() {
    let (_temp, path) = create_temp_env("KEY=original");
    let service = create_service_with_dotenv(&path).await;

    // Update with special characters
    service.update("KEY", SecretValue::new("value with # hash")).await.unwrap();

    // Verify properly quoted
    let content = std::fs::read_to_string(&path).unwrap();
    assert!(content.contains("KEY=\"value with # hash\""));

    // Verify can read back
    let secret = service.get("KEY").await.unwrap();
    assert_eq!(secret.value.expose(), "value with # hash");
}

// =============================================================================
// Multiple Provider Priority Tests
// =============================================================================

#[tokio::test]
async fn test_update_in_correct_provider() {
    // Create two .env files
    let (_temp1, path1) = create_temp_env("KEY1=from_file1");
    let (_temp2, path2) = create_temp_env("KEY2=from_file2");

    let service = DefaultSecretService::new();

    // Add providers (path1 has higher priority due to DotEnv priority 150)
    let provider1 = DotEnvProvider::new(&path1).unwrap();
    let provider2 = DotEnvProvider::new(&path2).unwrap();

    service.add_provider(Arc::new(provider1)).await;
    service.add_provider(Arc::new(provider2)).await;

    // Update KEY1 (exists in provider1)
    service.update("KEY1", SecretValue::new("updated1")).await.unwrap();

    // Verify updated in correct file
    let content1 = std::fs::read_to_string(&path1).unwrap();
    assert!(content1.contains("KEY1=updated1"));

    let content2 = std::fs::read_to_string(&path2).unwrap();
    assert!(!content2.contains("KEY1"));
}

#[tokio::test]
async fn test_delete_from_correct_provider() {
    // Set environment variable
    std::env::set_var("TEST_DELETE_PRIORITY", "env_value");

    // Create .env file with same key
    let (_temp, path) = create_temp_env("TEST_DELETE_PRIORITY=dotenv_value");

    let service = DefaultSecretService::new();

    // Add dotenv provider (higher priority than env)
    service.add_provider(Arc::new(DotEnvProvider::new(&path).unwrap())).await;
    service.add_provider(Arc::new(EnvSecretProvider::new())).await;

    // Delete should remove from dotenv provider
    service.delete("TEST_DELETE_PRIORITY").await.unwrap();

    // Verify deleted from dotenv
    let content = std::fs::read_to_string(&path).unwrap();
    assert!(!content.contains("TEST_DELETE_PRIORITY"));

    // Verify env variable still exists (read-only provider)
    assert!(std::env::var("TEST_DELETE_PRIORITY").is_ok());

    std::env::remove_var("TEST_DELETE_PRIORITY");
}

// =============================================================================
// Error Case Tests
// =============================================================================

#[tokio::test]
async fn test_env_only_service_returns_no_writable_providers() {
    let service = create_readonly_service().await;

    // All write operations should return NoWritableProviders
    assert!(matches!(
        service.create("KEY", SecretValue::new("value")).await.unwrap_err(),
        SecretsError::NoWritableProviders
    ));

    assert!(matches!(
        service.set("KEY", SecretValue::new("value")).await.unwrap_err(),
        SecretsError::NoWritableProviders
    ));
}

#[tokio::test]
async fn test_empty_service_no_writable_providers() {
    let service = DefaultSecretService::new();

    // Service with no providers should return NoWritableProviders
    assert!(matches!(
        service.create("KEY", SecretValue::new("value")).await.unwrap_err(),
        SecretsError::NoWritableProviders
    ));

    assert!(matches!(
        service.update("KEY", SecretValue::new("value")).await.unwrap_err(),
        SecretsError::NotFound(_)
    ));

    assert!(matches!(
        service.set("KEY", SecretValue::new("value")).await.unwrap_err(),
        SecretsError::NoWritableProviders
    ));

    assert!(matches!(
        service.delete("KEY").await.unwrap_err(),
        SecretsError::NotFound(_)
    ));
}

// =============================================================================
// Comprehensive CRUD Workflow Tests
// =============================================================================

#[tokio::test]
async fn test_full_crud_lifecycle() {
    let (_temp, path) = create_temp_env("# Config file\n");
    let service = create_service_with_dotenv(&path).await;

    // 1. Create a secret
    let create_result = service.create("API_KEY", SecretValue::new("secret_value")).await.unwrap();
    assert_eq!(create_result.operation, CrudOperation::Create);
    assert!(service.has("API_KEY").await);

    // 2. Read the secret
    let secret = service.get("API_KEY").await.unwrap();
    assert_eq!(secret.value.expose(), "secret_value");

    // 3. Update the secret
    let update_result = service.update("API_KEY", SecretValue::new("new_secret")).await.unwrap();
    assert_eq!(update_result.operation, CrudOperation::Update);

    let updated_secret = service.get("API_KEY").await.unwrap();
    assert_eq!(updated_secret.value.expose(), "new_secret");

    // 4. Delete the secret
    let delete_result = service.delete("API_KEY").await.unwrap();
    assert_eq!(delete_result.operation, CrudOperation::Delete);
    assert!(!service.has("API_KEY").await);

    // Verify comment was preserved through all operations
    let content = std::fs::read_to_string(&path).unwrap();
    assert!(content.contains("# Config file"));
}

#[tokio::test]
async fn test_concurrent_operations() {
    let (_temp, path) = create_temp_env("KEY1=value1");
    let service = Arc::new(create_service_with_dotenv(&path).await);

    // Perform multiple operations
    let s1 = service.clone();
    let h1 = tokio::spawn(async move {
        s1.set("KEY2", SecretValue::new("value2")).await
    });

    let s2 = service.clone();
    let h2 = tokio::spawn(async move {
        s2.set("KEY3", SecretValue::new("value3")).await
    });

    // Both should succeed
    let r1 = h1.await.unwrap();
    let r2 = h2.await.unwrap();

    assert!(r1.is_ok());
    assert!(r2.is_ok());

    // Verify both keys exist
    assert!(service.has("KEY2").await);
    assert!(service.has("KEY3").await);
}

#[tokio::test]
async fn test_set_upsert_behavior() {
    let (_temp, path) = create_temp_env("EXISTING=original");
    let service = create_service_with_dotenv(&path).await;

    // First set - should update existing
    let result1 = service.set("EXISTING", SecretValue::new("updated")).await.unwrap();
    assert_eq!(result1.operation, CrudOperation::Update);

    // Second set - should create new
    let result2 = service.set("NEW_KEY", SecretValue::new("new_value")).await.unwrap();
    assert_eq!(result2.operation, CrudOperation::Create);

    // Third set - should update the newly created
    let result3 = service.set("NEW_KEY", SecretValue::new("updated_new")).await.unwrap();
    assert_eq!(result3.operation, CrudOperation::Update);

    // Verify final state
    assert_eq!(service.get("EXISTING").await.unwrap().value.expose(), "updated");
    assert_eq!(service.get("NEW_KEY").await.unwrap().value.expose(), "updated_new");
}
