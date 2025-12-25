//! Integration tests for secret providers

use secrets_core::{EnvSecretProvider, SecretKey, SecretProvider};

#[cfg(feature = "dotenv")]
use secrets_core::DotEnvProvider;

// =============================================================================
// EnvSecretProvider Tests
// =============================================================================

#[test]
fn test_env_provider_name() {
    let provider = EnvSecretProvider::new();
    assert_eq!(provider.name(), "env");
}

#[test]
fn test_env_provider_is_configured() {
    let provider = EnvSecretProvider::new();
    assert!(provider.is_configured());
}

#[test]
fn test_env_provider_get_existing() {
    std::env::set_var("TEST_ENV_PROVIDER_GET", "test_value");

    let provider = EnvSecretProvider::new();
    let secret = provider.get(&SecretKey::new("TEST_ENV_PROVIDER_GET"));

    assert!(secret.is_ok());
    let secret = secret.unwrap();
    assert!(secret.is_some());
    assert_eq!(secret.unwrap().value.expose(), "test_value");

    std::env::remove_var("TEST_ENV_PROVIDER_GET");
}

#[test]
fn test_env_provider_get_nonexistent() {
    let provider = EnvSecretProvider::new();
    let secret = provider.get(&SecretKey::new("NONEXISTENT_KEY_12345"));

    assert!(secret.is_ok());
    assert!(secret.unwrap().is_none());
}

#[test]
fn test_env_provider_has() {
    std::env::set_var("TEST_ENV_PROVIDER_HAS", "value");

    let provider = EnvSecretProvider::new();
    assert!(provider.has(&SecretKey::new("TEST_ENV_PROVIDER_HAS")));
    assert!(!provider.has(&SecretKey::new("NONEXISTENT_KEY_12345")));

    std::env::remove_var("TEST_ENV_PROVIDER_HAS");
}

#[test]
fn test_env_provider_with_prefix() {
    std::env::set_var("APP_TEST_KEY", "prefixed_value");

    let provider = EnvSecretProvider::with_prefix("APP_");
    let secret = provider.get(&SecretKey::new("TEST_KEY"));

    assert!(secret.is_ok());
    let secret = secret.unwrap();
    assert!(secret.is_some());
    assert_eq!(secret.unwrap().value.expose(), "prefixed_value");

    std::env::remove_var("APP_TEST_KEY");
}

#[test]
fn test_env_provider_empty_value() {
    std::env::set_var("TEST_EMPTY_VALUE", "");

    let provider = EnvSecretProvider::new();
    let secret = provider.get(&SecretKey::new("TEST_EMPTY_VALUE"));

    assert!(secret.is_ok());
    // Empty values should return None
    assert!(secret.unwrap().is_none());

    std::env::remove_var("TEST_EMPTY_VALUE");
}

#[test]
fn test_env_provider_priority() {
    let provider = EnvSecretProvider::new();
    // Env provider should have lower priority (higher number)
    assert!(provider.priority() > 100);
}

// =============================================================================
// SecretKey Tests
// =============================================================================

#[test]
fn test_secret_key_name() {
    let key = SecretKey::new("MY_SECRET");
    assert_eq!(key.name(), "MY_SECRET");
}

#[test]
fn test_secret_key_display() {
    assert_eq!(format!("{}", SecretKey::new("CUSTOM")), "CUSTOM");
    assert_eq!(format!("{}", SecretKey::new("OPENAI_API_KEY")), "OPENAI_API_KEY");
}

// =============================================================================
// DotEnvProvider Tests (feature gated)
// =============================================================================

#[cfg(feature = "dotenv")]
mod dotenv_tests {
    use super::*;
    use std::io::Write;

    fn create_temp_env_file(content: &str) -> tempfile::NamedTempFile {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(content.as_bytes()).unwrap();
        file
    }

    #[test]
    fn test_dotenv_provider_name() {
        let content = "KEY=value";
        let file = create_temp_env_file(content);
        let provider = DotEnvProvider::new(file.path()).unwrap();
        assert_eq!(provider.name(), "dotenv");
    }

    #[test]
    fn test_dotenv_provider_get() {
        let content = "TEST_DOTENV_KEY=dotenv_value";
        let file = create_temp_env_file(content);
        let provider = DotEnvProvider::new(file.path()).unwrap();

        let secret = provider.get(&SecretKey::new("TEST_DOTENV_KEY"));
        assert!(secret.is_ok());
        let secret = secret.unwrap();
        assert!(secret.is_some());
        assert_eq!(secret.unwrap().value.expose(), "dotenv_value");
    }

    #[test]
    fn test_dotenv_provider_quoted_values() {
        let content = r#"
DOUBLE_QUOTED="double quoted value"
SINGLE_QUOTED='single quoted value'
"#;
        let file = create_temp_env_file(content);
        let provider = DotEnvProvider::new(file.path()).unwrap();

        let double = provider.get(&SecretKey::new("DOUBLE_QUOTED")).unwrap().unwrap();
        assert_eq!(double.value.expose(), "double quoted value");

        let single = provider.get(&SecretKey::new("SINGLE_QUOTED")).unwrap().unwrap();
        assert_eq!(single.value.expose(), "single quoted value");
    }

    #[test]
    fn test_dotenv_provider_comments() {
        let content = r#"
# This is a comment
KEY1=value1
# Another comment
KEY2=value2
"#;
        let file = create_temp_env_file(content);
        let provider = DotEnvProvider::new(file.path()).unwrap();

        assert!(provider.has(&SecretKey::new("KEY1")));
        assert!(provider.has(&SecretKey::new("KEY2")));
    }

    #[test]
    fn test_dotenv_provider_list_keys() {
        let content = "KEY1=value1\nKEY2=value2\nKEY3=value3";
        let file = create_temp_env_file(content);
        let provider = DotEnvProvider::new(file.path()).unwrap();

        let keys = provider.list_keys().unwrap();
        assert_eq!(keys.len(), 3);
    }

    #[test]
    fn test_dotenv_provider_priority() {
        let content = "KEY=value";
        let file = create_temp_env_file(content);
        let provider = DotEnvProvider::new(file.path()).unwrap();

        // DotEnv should have higher priority than env (lower number)
        let env_provider = EnvSecretProvider::new();
        assert!(provider.priority() < env_provider.priority());
    }

    #[test]
    fn test_dotenv_provider_file_not_found() {
        let result = DotEnvProvider::new("/nonexistent/path/.env");
        assert!(result.is_err());
    }
}

// =============================================================================
// KeychainProvider Tests (feature gated)
// =============================================================================

#[cfg(feature = "keychain")]
mod keychain_tests {
    use secrets_core::{KeychainProvider, SecretKey, SecretProvider, SecretSource, SecretValue};

    // Use a unique service name to avoid conflicts with real secrets
    const TEST_SERVICE: &str = "swe-studio-test";

    // Generate unique key names to avoid test pollution
    fn test_key(name: &str) -> SecretKey {
        SecretKey::new(format!("TEST_KEYCHAIN_{}", name))
    }

    // Helper to clean up a key (ignore errors if it doesn't exist)
    fn cleanup_key(provider: &KeychainProvider, key: &SecretKey) {
        let _ = provider.delete(key);
    }

    /// Check if keychain service is available
    /// Returns false on headless Linux (no D-Bus), CI environments, etc.
    fn keychain_available() -> bool {
        let provider = KeychainProvider::with_service(TEST_SERVICE);
        let test_key = SecretKey::new("__KEYCHAIN_AVAILABILITY_CHECK__");

        // Try a simple operation - if it fails with D-Bus error, keychain is unavailable
        match provider.set(&test_key, &SecretValue::new("test")) {
            Ok(_) => {
                // Clean up test key
                let _ = provider.delete(&test_key);
                true
            }
            Err(e) => {
                let err_str = format!("{:?}", e);
                // D-Bus errors indicate no desktop session
                if err_str.contains("DBus") || err_str.contains("dbus") {
                    eprintln!("Keychain not available (no D-Bus session): {}", err_str);
                    false
                } else {
                    // Other errors might be transient, assume available
                    true
                }
            }
        }
    }

    /// Macro to skip tests when keychain is unavailable
    macro_rules! require_keychain {
        () => {
            if !keychain_available() {
                eprintln!("SKIPPED: Keychain not available (headless/CI environment)");
                return;
            }
        };
    }

    #[test]
    fn test_keychain_provider_name() {
        let provider = KeychainProvider::new();
        assert_eq!(provider.name(), "keychain");
    }

    #[test]
    fn test_keychain_provider_is_configured() {
        let provider = KeychainProvider::new();
        assert!(provider.is_configured());
    }

    #[test]
    fn test_keychain_provider_supports_write() {
        let provider = KeychainProvider::new();
        assert!(provider.supports_write());
    }

    #[test]
    fn test_keychain_provider_priority() {
        let provider = KeychainProvider::new();
        let env_provider = super::EnvSecretProvider::new();
        // Keychain should have higher priority (lower number) than env
        assert!(provider.priority() < env_provider.priority());
    }

    #[test]
    fn test_keychain_provider_custom_service() {
        let provider = KeychainProvider::with_service("my-custom-app");
        assert_eq!(provider.name(), "keychain");
    }

    #[test]
    fn test_keychain_crud_create_read_delete() {
        require_keychain!();

        let provider = KeychainProvider::with_service(TEST_SERVICE);
        let key = test_key("CRUD_CREATE");

        // Cleanup from any previous failed test
        cleanup_key(&provider, &key);

        // Create
        let result = provider.create(&key, &SecretValue::new("test_value_123"));
        assert!(result.is_ok(), "Create failed: {:?}", result.err());

        // Read
        let secret = provider.get(&key);
        assert!(secret.is_ok());
        let secret = secret.unwrap();
        assert!(secret.is_some(), "Secret not found after create");
        let secret = secret.unwrap();
        assert_eq!(secret.value.expose(), "test_value_123");
        assert_eq!(secret.source, SecretSource::Keychain);

        // Delete
        let result = provider.delete(&key);
        assert!(result.is_ok(), "Delete failed: {:?}", result.err());

        // Verify deleted
        let secret = provider.get(&key).unwrap();
        assert!(secret.is_none(), "Secret still exists after delete");
    }

    #[test]
    fn test_keychain_crud_update() {
        require_keychain!();

        let provider = KeychainProvider::with_service(TEST_SERVICE);
        let key = test_key("CRUD_UPDATE");

        // Cleanup
        cleanup_key(&provider, &key);

        // Create initial value
        provider.create(&key, &SecretValue::new("initial_value")).unwrap();

        // Update
        let result = provider.update(&key, &SecretValue::new("updated_value"));
        assert!(result.is_ok(), "Update failed: {:?}", result.err());

        // Verify updated
        let secret = provider.get(&key).unwrap().unwrap();
        assert_eq!(secret.value.expose(), "updated_value");

        // Cleanup
        cleanup_key(&provider, &key);
    }

    #[test]
    fn test_keychain_crud_set_upsert() {
        require_keychain!();

        let provider = KeychainProvider::with_service(TEST_SERVICE);
        let key = test_key("CRUD_SET");

        // Cleanup
        cleanup_key(&provider, &key);

        // Set (create)
        let result = provider.set(&key, &SecretValue::new("first_value"));
        assert!(result.is_ok());

        let secret = provider.get(&key).unwrap().unwrap();
        assert_eq!(secret.value.expose(), "first_value");

        // Set (update)
        let result = provider.set(&key, &SecretValue::new("second_value"));
        assert!(result.is_ok());

        let secret = provider.get(&key).unwrap().unwrap();
        assert_eq!(secret.value.expose(), "second_value");

        // Cleanup
        cleanup_key(&provider, &key);
    }

    #[test]
    fn test_keychain_get_nonexistent() {
        require_keychain!();

        let provider = KeychainProvider::with_service(TEST_SERVICE);
        let key = test_key("NONEXISTENT_KEY_12345");

        let secret = provider.get(&key);
        assert!(secret.is_ok());
        assert!(secret.unwrap().is_none());
    }

    #[test]
    fn test_keychain_has() {
        require_keychain!();

        let provider = KeychainProvider::with_service(TEST_SERVICE);
        let key = test_key("HAS_CHECK");

        // Cleanup
        cleanup_key(&provider, &key);

        // Should not exist initially
        assert!(!provider.has(&key));

        // Create it
        provider.set(&key, &SecretValue::new("value")).unwrap();

        // Should exist now
        assert!(provider.has(&key));

        // Cleanup
        cleanup_key(&provider, &key);
    }

    #[test]
    fn test_keychain_create_already_exists() {
        require_keychain!();

        let provider = KeychainProvider::with_service(TEST_SERVICE);
        let key = test_key("ALREADY_EXISTS");

        // Cleanup
        cleanup_key(&provider, &key);

        // Create first time
        provider.create(&key, &SecretValue::new("value1")).unwrap();

        // Create again should fail
        let result = provider.create(&key, &SecretValue::new("value2"));
        assert!(result.is_err());

        // Cleanup
        cleanup_key(&provider, &key);
    }

    #[test]
    fn test_keychain_update_not_found() {
        require_keychain!();

        let provider = KeychainProvider::with_service(TEST_SERVICE);
        let key = test_key("UPDATE_NOT_FOUND");

        // Cleanup to ensure it doesn't exist
        cleanup_key(&provider, &key);

        // Update non-existent should fail
        let result = provider.update(&key, &SecretValue::new("value"));
        assert!(result.is_err());
    }

    #[test]
    fn test_keychain_delete_not_found() {
        require_keychain!();

        let provider = KeychainProvider::with_service(TEST_SERVICE);
        let key = test_key("DELETE_NOT_FOUND");

        // Cleanup to ensure it doesn't exist
        cleanup_key(&provider, &key);

        // Delete non-existent should fail
        let result = provider.delete(&key);
        assert!(result.is_err());
    }

    #[test]
    fn test_keychain_special_characters_in_value() {
        require_keychain!();

        let provider = KeychainProvider::with_service(TEST_SERVICE);
        let key = test_key("SPECIAL_CHARS");

        // Cleanup
        cleanup_key(&provider, &key);

        // Test with special characters
        let special_value = "sk-abc123!@#$%^&*()_+-=[]{}|;':\",./<>?`~\n\ttab";
        provider.set(&key, &SecretValue::new(special_value)).unwrap();

        let secret = provider.get(&key).unwrap().unwrap();
        assert_eq!(secret.value.expose(), special_value);

        // Cleanup
        cleanup_key(&provider, &key);
    }

    #[test]
    fn test_keychain_unicode_value() {
        require_keychain!();

        let provider = KeychainProvider::with_service(TEST_SERVICE);
        let key = test_key("UNICODE");

        // Cleanup
        cleanup_key(&provider, &key);

        // Test with unicode
        let unicode_value = "日本語テスト 🔐 émoji ñ";
        provider.set(&key, &SecretValue::new(unicode_value)).unwrap();

        let secret = provider.get(&key).unwrap().unwrap();
        assert_eq!(secret.value.expose(), unicode_value);

        // Cleanup
        cleanup_key(&provider, &key);
    }

    #[test]
    fn test_keychain_long_value() {
        require_keychain!();

        let provider = KeychainProvider::with_service(TEST_SERVICE);
        let key = test_key("LONG_VALUE");

        // Cleanup
        cleanup_key(&provider, &key);

        // Test with a long value (4KB)
        let long_value = "x".repeat(4096);
        provider.set(&key, &SecretValue::new(&long_value)).unwrap();

        let secret = provider.get(&key).unwrap().unwrap();
        assert_eq!(secret.value.expose(), long_value);

        // Cleanup
        cleanup_key(&provider, &key);
    }
}

// =============================================================================
// VaultProvider Tests (feature gated)
// =============================================================================

#[cfg(feature = "vault")]
mod vault_tests {
    #[allow(unused_imports)]
    use secrets_core::{SecretKey, SecretProvider, VaultProvider, VaultProviderBuilder};

    // Note: These tests require a running Vault/OpenBao server
    // Set VAULT_ADDR and VAULT_TOKEN environment variables
    //
    // Quick test setup with Docker:
    // docker run --cap-add=IPC_LOCK -d -p 8200:8200 \
    //   -e VAULT_DEV_ROOT_TOKEN_ID=test-token \
    //   hashicorp/vault:latest
    //
    // Or with OpenBao:
    // docker run --cap-add=IPC_LOCK -d -p 8200:8200 \
    //   -e BAO_DEV_ROOT_TOKEN_ID=test-token \
    //   ghcr.io/openbao/openbao:latest server -dev

    const TEST_VAULT_ADDR: &str = "http://127.0.0.1:8200";
    const TEST_VAULT_TOKEN: &str = "test-token";

    /// Check if Vault is available for testing
    fn vault_available() -> bool {
        // Check if environment variables are set for explicit testing
        if std::env::var("VAULT_TEST_ENABLED").is_ok() {
            return true;
        }

        // By default, skip Vault integration tests (require explicit opt-in)
        // Set VAULT_TEST_ENABLED=1 to run these tests
        false
    }

    /// Macro to skip tests when Vault is unavailable
    macro_rules! require_vault {
        () => {
            if !vault_available() {
                eprintln!("SKIPPED: Vault server not available");
                return;
            }
        };
    }

    #[test]
    fn test_vault_builder_missing_address() {
        let result = VaultProviderBuilder::new().token("test-token").build();
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(format!("{}", err).contains("address"));
    }

    #[test]
    fn test_vault_builder_missing_token() {
        let result = VaultProviderBuilder::new()
            .address("http://localhost:8200")
            .build();
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(format!("{}", err).contains("token"));
    }

    #[test]
    fn test_vault_builder_with_all_options() {
        let result = VaultProviderBuilder::new()
            .address("http://localhost:8200")
            .token("test-token")
            .mount("kv")
            .path_prefix("myapp")
            .namespace("admin")
            .build();

        assert!(result.is_ok());
        let provider = result.unwrap();
        assert_eq!(provider.name(), "vault");
    }

    #[test]
    fn test_vault_provider_name() {
        let provider = VaultProvider::new("http://localhost:8200", "test-token").unwrap();
        assert_eq!(provider.name(), "vault");
    }

    #[test]
    fn test_vault_provider_priority() {
        let provider = VaultProvider::new("http://localhost:8200", "test-token").unwrap();
        // Vault should have higher priority (lower number) than keychain (50) and env (200)
        assert!(provider.priority() < 50);
    }

    #[test]
    fn test_vault_supports_write() {
        let provider = VaultProvider::new("http://localhost:8200", "test-token").unwrap();
        assert!(provider.supports_write());
    }

    #[test]
    fn test_vault_from_env_missing_vars() {
        // Clear env vars to ensure test isolation
        std::env::remove_var("VAULT_ADDR");
        std::env::remove_var("VAULT_TOKEN");

        let result = VaultProvider::from_env();
        assert!(result.is_err());
    }

    #[test]
    fn test_vault_from_env_with_vars() {
        // Set env vars temporarily
        std::env::set_var("VAULT_ADDR", "http://localhost:8200");
        std::env::set_var("VAULT_TOKEN", "test-token");

        let result = VaultProvider::from_env();
        assert!(result.is_ok());

        // Cleanup
        std::env::remove_var("VAULT_ADDR");
        std::env::remove_var("VAULT_TOKEN");
    }

    // Integration tests requiring a running Vault server
    // These are skipped if Vault is not available

    #[tokio::test]
    async fn test_vault_health_check() {
        require_vault!();

        let provider = VaultProvider::new(TEST_VAULT_ADDR, TEST_VAULT_TOKEN).unwrap();
        let health = provider.health_check().await;
        assert!(health.is_ok(), "Health check failed: {:?}", health.err());
    }

    // Note: CRUD tests require a multi-threaded tokio runtime due to block_in_place
    // Run with: cargo test --features vault -- --test-threads=1
    //
    // These tests are commented out as they require a running Vault server
    // Uncomment when testing with a local Vault/OpenBao instance
    /*
    #[tokio::test]
    async fn test_vault_crud() {
        require_vault!();

        let provider = VaultProvider::builder()
            .address(TEST_VAULT_ADDR)
            .token(TEST_VAULT_TOKEN)
            .path_prefix("swe-studio-test")
            .build()
            .unwrap();

        let key = SecretKey::new("TEST_VAULT_SECRET");
        let value = secrets_core::SecretValue::new("test_value_123");

        // Create
        let result = provider.set(&key, &value);
        assert!(result.is_ok(), "Set failed: {:?}", result.err());

        // Read
        let secret = provider.get(&key);
        assert!(secret.is_ok());
        let secret = secret.unwrap();
        assert!(secret.is_some());
        assert_eq!(secret.unwrap().value.expose(), "test_value_123");

        // Delete
        let result = provider.delete(&key);
        assert!(result.is_ok(), "Delete failed: {:?}", result.err());

        // Verify deleted
        let secret = provider.get(&key).unwrap();
        assert!(secret.is_none());
    }
    */
}
