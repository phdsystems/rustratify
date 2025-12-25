//! Test fixtures and utilities (L4: Core - Testing).
//!
//! These utilities are provided for consumers writing tests against Rustratify.
//! Common test fixtures and utilities.
//!
//! Note: For filesystem operations, use the `tempfile` crate.
//! For observability in tests, use `rustboot-observability`.

#![allow(dead_code)] // Test utilities - may not be used internally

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
