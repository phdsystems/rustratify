//! Provider testing utilities and macros
//!
//! This module provides utilities for testing provider implementations,
//! including environment variable management, test generation macros,
//! and builder pattern macros.

use std::sync::Mutex;

// =============================================================================
// Builder Pattern Macros
// =============================================================================

/// Generates builder setter methods that take `impl Into<String>` and wrap in `Some`.
///
/// This macro reduces boilerplate for common builder patterns where setters:
/// 1. Take `impl Into<String>` for ergonomic API
/// 2. Convert to `Some(value.into())` for `Option<String>` fields
/// 3. Return `Self` for method chaining
///
/// # Syntax
///
/// ```ignore
/// builder_setters! {
///     /// Documentation for method
///     field_name => method_name,
///
///     /// Another doc comment
///     other_field => other_method,
/// }
/// ```
///
/// # Generated Code
///
/// For each entry `field => method`, generates:
/// ```ignore
/// /// Documentation (from macro input)
/// pub fn method(mut self, value: impl Into<String>) -> Self {
///     self.field = Some(value.into());
///     self
/// }
/// ```
///
/// # Example
///
/// ```ignore
/// use test_utils::builder_setters;
///
/// pub struct VaultProviderBuilder {
///     address: Option<String>,
///     token: Option<String>,
///     mount: Option<String>,
/// }
///
/// impl VaultProviderBuilder {
///     builder_setters! {
///         /// Set the Vault server address
///         address => address,
///         /// Set the authentication token
///         token => token,
///         /// Set the KV2 mount path (default: "secret")
///         mount => mount,
///     }
/// }
/// ```
///
/// # Multiple Fields with Same Pattern
///
/// The macro works best when you have multiple fields that all follow the
/// `Option<String>` + `impl Into<String>` pattern. For single fields or
/// fields with custom types, write the setter manually.
#[macro_export]
macro_rules! builder_setters {
    // Match documentation + field => method pairs, comma-separated
    ($(
        $(#[$meta:meta])*
        $field:ident => $method:ident
    ),* $(,)?) => {
        $(
            $(#[$meta])*
            pub fn $method(mut self, value: impl Into<String>) -> Self {
                self.$field = Some(value.into());
                self
            }
        )*
    };
}

/// Generates builder setter methods with custom types.
///
/// Similar to `builder_setters!` but allows specifying the type and whether
/// to wrap in `Some` or assign directly.
///
/// # Syntax
///
/// ```ignore
/// builder_setters_typed! {
///     /// Documentation
///     field_name: Type => method_name [option],
///
///     /// Direct assignment (no Some wrapper)
///     other_field: OtherType => other_method [direct],
/// }
/// ```
///
/// # Modes
///
/// - `option`: Wraps value in `Some(value)` for `Option<T>` fields
/// - `direct`: Assigns value directly (no wrapping)
///
/// # Example
///
/// ```ignore
/// use test_utils::builder_setters_typed;
///
/// pub struct ConfigBuilder {
///     timeout: Option<u64>,
///     retries: u32,
/// }
///
/// impl ConfigBuilder {
///     builder_setters_typed! {
///         /// Set timeout in milliseconds
///         timeout: u64 => with_timeout [option],
///         /// Set retry count
///         retries: u32 => with_retries [direct],
///     }
/// }
/// ```
#[macro_export]
macro_rules! builder_setters_typed {
    // Match typed setters with mode specifier
    ($(
        $(#[$meta:meta])*
        $field:ident : $ty:ty => $method:ident [$mode:ident]
    ),* $(,)?) => {
        $(
            $crate::builder_setters_typed!(@impl $(#[$meta])* $field : $ty => $method [$mode]);
        )*
    };

    // Option mode - wrap in Some
    (@impl $(#[$meta:meta])* $field:ident : $ty:ty => $method:ident [option]) => {
        $(#[$meta])*
        pub fn $method(mut self, value: $ty) -> Self {
            self.$field = Some(value);
            self
        }
    };

    // Direct mode - assign directly
    (@impl $(#[$meta:meta])* $field:ident : $ty:ty => $method:ident [direct]) => {
        $(#[$meta])*
        pub fn $method(mut self, value: $ty) -> Self {
            self.$field = value;
            self
        }
    };
}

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
