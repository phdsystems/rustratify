//! Test fixtures and utilities (L4: Core - Testing).
//!
//! These utilities are provided for consumers writing tests against Rustratify.
//! Common test fixtures and utilities.

#![allow(dead_code)] // Test utilities - may not be used internally

use std::path::{Path, PathBuf};
use std::sync::Once;

static INIT: Once = Once::new();

/// Initialize test environment (logging, etc.).
pub fn init_test_env() {
    INIT.call_once(|| {
        // Initialize tracing for tests
        let _ = tracing_subscriber::fmt()
            .with_test_writer()
            .with_max_level(tracing::Level::DEBUG)
            .try_init();
    });
}

/// Create a temporary test directory.
pub fn temp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rustratify_test_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Clean up a temporary directory.
pub fn cleanup_temp_dir(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
}

/// Create a test file with content.
pub fn create_test_file(dir: &Path, name: &str, content: &str) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, content).unwrap();
    path
}

/// Assert that two strings are equal, showing diff on failure.
#[macro_export]
macro_rules! assert_str_eq {
    ($left:expr, $right:expr) => {{
        let left = $left;
        let right = $right;
        if left != right {
            panic!(
                "assertion failed: strings not equal\nleft:  \"{}\"\nright: \"{}\"",
                left, right
            );
        }
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_temp_dir() {
        let dir = temp_dir();
        assert!(dir.exists());
        cleanup_temp_dir(&dir);
        assert!(!dir.exists());
    }

    #[test]
    fn test_create_test_file() {
        let dir = temp_dir();
        let file = create_test_file(&dir, "test.txt", "content");
        assert!(file.exists());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "content");
        cleanup_temp_dir(&dir);
    }
}
