//! Provider testing utilities and macros
//!
//! This module provides utilities for testing provider implementations,
//! including environment variable management and test generation macros.

use std::sync::Mutex;

/// RAII guard for environment variable management in tests.
///
/// Automatically saves the current value of an environment variable,
/// and restores it when dropped. This prevents test pollution.
///
/// # Example
/// ```no_run
/// use test_utils::provider_testing::EnvGuard;
///
/// let guard = EnvGuard::new("API_KEY");
/// guard.remove(); // Remove for testing
/// // ... test code ...
/// // Original value restored on drop
/// ```
pub struct EnvGuard {
    key: String,
    original: Option<String>,
    _lock: std::sync::MutexGuard<'static, ()>,
}

// Global lock to ensure env var tests don't interfere with each other
static ENV_LOCK: Mutex<()> = Mutex::new(());

impl EnvGuard {
    /// Create a new environment variable guard
    pub fn new(key: &str) -> Self {
        let lock = ENV_LOCK.lock().unwrap();
        let original = std::env::var(key).ok();
        Self {
            key: key.to_string(),
            original,
            _lock: lock,
        }
    }

    /// Remove the environment variable temporarily
    pub fn remove(&self) {
        std::env::remove_var(&self.key);
    }

    /// Set the environment variable to a new value temporarily
    pub fn set(&self, value: &str) {
        std::env::set_var(&self.key, value);
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        if let Some(val) = &self.original {
            std::env::set_var(&self.key, val);
        } else {
            std::env::remove_var(&self.key);
        }
    }
}

/// Generates standard provider test functions.
///
/// This macro reduces 50+ lines of repetitive test code to a single invocation.
///
/// # Generated Tests
/// - `test_provider_name()` - Verifies provider name
/// - `test_provider_is_configured()` - Tests configuration state
/// - `test_from_env_without_key()` - Tests missing environment variable
///
/// # Usage
/// ```ignore
/// test_provider!(
///     OpenAiProvider,
///     name: "openai",
///     env_key: "OPENAI_API_KEY",
///     constructor: |key| OpenAiProvider::new(key)
/// );
/// ```
#[macro_export]
macro_rules! test_provider {
    // Basic provider tests with environment key
    (
        $provider_type:ty,
        name: $name:expr,
        env_key: $env_key:expr,
        constructor: $constructor:expr
    ) => {
        #[test]
        fn test_provider_name() {
            let provider = $constructor("test-key".to_string());
            assert_eq!(provider.name(), $name);
        }

        #[test]
        fn test_provider_is_configured() {
            let configured = $constructor("test-key".to_string());
            assert!(configured.is_configured());

            let not_configured = $constructor("".to_string());
            assert!(!not_configured.is_configured());
        }

        #[test]
        fn test_from_env_without_key() {
            use $crate::provider_testing::EnvGuard;

            let guard = EnvGuard::new($env_key);
            guard.remove();

            let result = <$provider_type>::from_env();
            assert!(result.is_err());
        }
    };

    // With models support
    (
        $provider_type:ty,
        name: $name:expr,
        env_key: $env_key:expr,
        constructor: $constructor:expr,
        models: $models:expr
    ) => {
        test_provider!($provider_type, name: $name, env_key: $env_key, constructor: $constructor);

        #[test]
        fn test_provider_models() {
            let provider = $constructor("test-key".to_string());
            let models = provider.models();
            assert!(!models.is_empty());
            assert_eq!(models, $models);
        }

        #[test]
        fn test_provider_supports_model() {
            let provider = $constructor("test-key".to_string());
            assert!(provider.supports($models[0]));
            assert!(!provider.supports("nonexistent-model"));
        }
    };
}
