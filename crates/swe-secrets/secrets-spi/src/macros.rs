//! Helper macros for secrets providers
//!
//! This module provides convenience macros for common operations
//! in secret provider implementations, reducing boilerplate code.

/// Bridge async code to sync context using tokio's `block_in_place`.
///
/// This macro simplifies the common pattern of calling async functions from
/// synchronous code by wrapping them with `tokio::task::block_in_place` and
/// `tokio::runtime::Handle::current().block_on()`.
///
/// # Requirements
///
/// - The calling code must be running within a tokio multi-threaded runtime
/// - The `tokio` crate must be available in the caller's scope
///
/// # Example
///
/// ```ignore
/// use secrets_spi::block_on_async;
///
/// impl SecretProvider for MyProvider {
///     fn get(&self, key: &SecretKey) -> SecretsResult<Option<Secret>> {
///         let client = &self.client;
///         let path = self.secret_path(key);
///
///         // Instead of:
///         // let result = tokio::task::block_in_place(|| {
///         //     tokio::runtime::Handle::current().block_on(async {
///         //         Self::read_async(client, &path).await
///         //     })
///         // });
///
///         // Use:
///         let result = block_on_async!(Self::read_async(client, &path));
///
///         // Process result...
///         Ok(None)
///     }
/// }
/// ```
///
/// # Multiple Statements
///
/// The macro also supports multiple statements in a block:
///
/// ```ignore
/// let result = block_on_async!({
///     let step1 = some_async_fn().await?;
///     let step2 = another_async_fn(step1).await?;
///     Ok(step2)
/// });
/// ```
#[macro_export]
macro_rules! block_on_async {
    // Single async expression
    ($async_expr:expr) => {
        ::tokio::task::block_in_place(|| {
            ::tokio::runtime::Handle::current().block_on(async { $async_expr.await })
        })
    };
    // Block with multiple statements (user provides the async block body)
    ({ $($body:tt)* }) => {
        ::tokio::task::block_in_place(|| {
            ::tokio::runtime::Handle::current().block_on(async { $($body)* })
        })
    };
}

/// Acquire a read lock on an `RwLock`, returning a `SecretsError::PersistenceFailed` on failure.
///
/// This macro reduces boilerplate for acquiring read locks with proper error handling.
/// It works with any `RwLock<T>` and returns the read guard on success.
///
/// # Example
///
/// ```ignore
/// use std::sync::RwLock;
/// use secrets_spi::{acquire_read_lock, SecretsError, SecretsResult};
///
/// fn read_data(lock: &RwLock<String>) -> SecretsResult<String> {
///     let guard = acquire_read_lock!(lock);
///     Ok(guard.clone())
/// }
/// ```
///
/// # Equivalent Code
///
/// ```ignore
/// let guard = lock.read().map_err(|_| {
///     SecretsError::PersistenceFailed("Failed to acquire read lock".to_string())
/// })?;
/// ```
#[macro_export]
macro_rules! acquire_read_lock {
    ($lock:expr) => {
        $lock.read().map_err(|_| {
            $crate::SecretsError::PersistenceFailed("Failed to acquire read lock".to_string())
        })?
    };
    ($lock:expr, $context:expr) => {
        $lock.read().map_err(|_| {
            $crate::SecretsError::PersistenceFailed(format!(
                "Failed to acquire read lock: {}",
                $context
            ))
        })?
    };
}

/// Acquire a write lock on an `RwLock`, returning a `SecretsError::PersistenceFailed` on failure.
///
/// This macro reduces boilerplate for acquiring write locks with proper error handling.
/// It works with any `RwLock<T>` and returns the write guard on success.
///
/// # Example
///
/// ```ignore
/// use std::sync::RwLock;
/// use secrets_spi::{acquire_write_lock, SecretsError, SecretsResult};
///
/// fn write_data(lock: &RwLock<String>, value: String) -> SecretsResult<()> {
///     let mut guard = acquire_write_lock!(lock);
///     *guard = value;
///     Ok(())
/// }
/// ```
///
/// # Equivalent Code
///
/// ```ignore
/// let mut guard = lock.write().map_err(|_| {
///     SecretsError::PersistenceFailed("Failed to acquire write lock".to_string())
/// })?;
/// ```
#[macro_export]
macro_rules! acquire_write_lock {
    ($lock:expr) => {
        $lock.write().map_err(|_| {
            $crate::SecretsError::PersistenceFailed("Failed to acquire write lock".to_string())
        })?
    };
    ($lock:expr, $context:expr) => {
        $lock.write().map_err(|_| {
            $crate::SecretsError::PersistenceFailed(format!(
                "Failed to acquire write lock: {}",
                $context
            ))
        })?
    };
}

/// Implements key tracking methods for secret providers.
///
/// Many secret providers need to track known keys locally because the underlying
/// storage may not support listing (e.g., OS keychain) or for performance reasons
/// (e.g., caching vault keys). This macro generates the standard `track_key` and
/// `untrack_key` methods.
///
/// # Requirements
///
/// The implementing struct must have a field of type `RwLock<Vec<String>>`.
///
/// # Example
///
/// ```rust,ignore
/// use std::sync::RwLock;
/// use secrets_spi::impl_key_tracking;
///
/// pub struct MyProvider {
///     known_keys: RwLock<Vec<String>>,
/// }
///
/// impl MyProvider {
///     impl_key_tracking!(known_keys);
///
///     pub fn store(&self, key: &str) {
///         // ... store the secret ...
///         self.track_key(key);
///     }
///
///     pub fn remove(&self, key: &str) {
///         // ... remove the secret ...
///         self.untrack_key(key);
///     }
/// }
/// ```
#[macro_export]
macro_rules! impl_key_tracking {
    ($field:ident) => {
        /// Track a key as known (for list_keys support)
        fn track_key(&self, key: &str) {
            if let Ok(mut keys) = self.$field.write() {
                if !keys.contains(&key.to_string()) {
                    keys.push(key.to_string());
                }
            }
        }

        /// Remove a key from tracking
        fn untrack_key(&self, key: &str) {
            if let Ok(mut keys) = self.$field.write() {
                keys.retain(|k| k != key);
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use crate::{SecretsError, SecretsResult};
    use std::sync::RwLock;

    #[test]
    fn test_acquire_read_lock_success() {
        fn read_value(lock: &RwLock<i32>) -> SecretsResult<i32> {
            let guard = acquire_read_lock!(lock);
            Ok(*guard)
        }

        let lock = RwLock::new(42);
        assert_eq!(read_value(&lock).unwrap(), 42);
    }

    #[test]
    fn test_acquire_write_lock_success() {
        fn write_value(lock: &RwLock<i32>, value: i32) -> SecretsResult<()> {
            let mut guard = acquire_write_lock!(lock);
            *guard = value;
            Ok(())
        }

        let lock = RwLock::new(0);
        write_value(&lock, 42).unwrap();
        assert_eq!(*lock.read().unwrap(), 42);
    }

    #[test]
    fn test_acquire_read_lock_with_context() {
        fn read_value(lock: &RwLock<i32>) -> SecretsResult<i32> {
            let guard = acquire_read_lock!(lock, "reading config");
            Ok(*guard)
        }

        let lock = RwLock::new(42);
        assert_eq!(read_value(&lock).unwrap(), 42);
    }

    #[test]
    fn test_acquire_write_lock_with_context() {
        fn write_value(lock: &RwLock<i32>, value: i32) -> SecretsResult<()> {
            let mut guard = acquire_write_lock!(lock, "updating config");
            *guard = value;
            Ok(())
        }

        let lock = RwLock::new(0);
        write_value(&lock, 42).unwrap();
        assert_eq!(*lock.read().unwrap(), 42);
    }

    #[test]
    fn test_poisoned_read_lock_returns_error() {
        use std::panic::{catch_unwind, AssertUnwindSafe};

        fn read_value(lock: &RwLock<i32>) -> SecretsResult<i32> {
            let guard = acquire_read_lock!(lock);
            Ok(*guard)
        }

        let lock = RwLock::new(42);

        // Poison the lock by panicking while holding a write guard
        let _ = catch_unwind(AssertUnwindSafe(|| {
            let _guard = lock.write().unwrap();
            panic!("intentional panic to poison the lock");
        }));

        // Now try to read - should fail with PersistenceFailed
        let result = read_value(&lock);
        assert!(matches!(result, Err(SecretsError::PersistenceFailed(_))));
    }

    #[test]
    fn test_poisoned_write_lock_returns_error() {
        use std::panic::{catch_unwind, AssertUnwindSafe};

        fn write_value(lock: &RwLock<i32>, value: i32) -> SecretsResult<()> {
            let mut guard = acquire_write_lock!(lock);
            *guard = value;
            Ok(())
        }

        let lock = RwLock::new(42);

        // Poison the lock by panicking while holding a write guard
        let _ = catch_unwind(AssertUnwindSafe(|| {
            let _guard = lock.write().unwrap();
            panic!("intentional panic to poison the lock");
        }));

        // Now try to write - should fail with PersistenceFailed
        let result = write_value(&lock, 100);
        assert!(matches!(result, Err(SecretsError::PersistenceFailed(_))));
    }

    mod key_tracking_tests {
        use std::sync::RwLock;

        struct TestProvider {
            known_keys: RwLock<Vec<String>>,
        }

        impl TestProvider {
            impl_key_tracking!(known_keys);

            fn new() -> Self {
                Self {
                    known_keys: RwLock::new(Vec::new()),
                }
            }

            fn get_keys(&self) -> Vec<String> {
                self.known_keys.read().unwrap().clone()
            }
        }

        #[test]
        fn test_track_key_adds_new_key() {
            let provider = TestProvider::new();
            provider.track_key("API_KEY");
            assert_eq!(provider.get_keys(), vec!["API_KEY".to_string()]);
        }

        #[test]
        fn test_track_key_does_not_duplicate() {
            let provider = TestProvider::new();
            provider.track_key("API_KEY");
            provider.track_key("API_KEY");
            assert_eq!(provider.get_keys(), vec!["API_KEY".to_string()]);
        }

        #[test]
        fn test_track_multiple_keys() {
            let provider = TestProvider::new();
            provider.track_key("KEY_A");
            provider.track_key("KEY_B");
            provider.track_key("KEY_C");
            let keys = provider.get_keys();
            assert_eq!(keys.len(), 3);
            assert!(keys.contains(&"KEY_A".to_string()));
            assert!(keys.contains(&"KEY_B".to_string()));
            assert!(keys.contains(&"KEY_C".to_string()));
        }

        #[test]
        fn test_untrack_key_removes_key() {
            let provider = TestProvider::new();
            provider.track_key("API_KEY");
            provider.untrack_key("API_KEY");
            assert!(provider.get_keys().is_empty());
        }

        #[test]
        fn test_untrack_nonexistent_key_is_safe() {
            let provider = TestProvider::new();
            provider.track_key("API_KEY");
            provider.untrack_key("OTHER_KEY");
            assert_eq!(provider.get_keys(), vec!["API_KEY".to_string()]);
        }

        #[test]
        fn test_untrack_leaves_other_keys() {
            let provider = TestProvider::new();
            provider.track_key("KEY_A");
            provider.track_key("KEY_B");
            provider.track_key("KEY_C");
            provider.untrack_key("KEY_B");
            let keys = provider.get_keys();
            assert_eq!(keys.len(), 2);
            assert!(keys.contains(&"KEY_A".to_string()));
            assert!(keys.contains(&"KEY_C".to_string()));
            assert!(!keys.contains(&"KEY_B".to_string()));
        }
    }
}
