//! Configuration traits for SEA modules (L4: Core - Traits).
//!
//! This module provides base traits for configuration types used across SEA layers.

use std::path::Path;
use std::time::Duration;

/// Base trait for configuration types.
///
/// Implement this trait for your domain-specific configuration structs
/// to enable common configuration patterns.
///
/// # Example
///
/// ```rust
/// use rustratify::Config;
/// use std::time::Duration;
///
/// #[derive(Debug, Clone)]
/// struct MyConfig {
///     name: String,
///     timeout_ms: u64,
///     verbose: bool,
/// }
///
/// impl Config for MyConfig {
///     fn name(&self) -> &str {
///         &self.name
///     }
///
///     fn timeout(&self) -> Option<Duration> {
///         Some(Duration::from_millis(self.timeout_ms))
///     }
///
///     fn is_verbose(&self) -> bool {
///         self.verbose
///     }
/// }
/// ```
pub trait Config: Send + Sync {
    /// Returns the configuration name/identifier.
    fn name(&self) -> &str {
        "default"
    }

    /// Returns the timeout duration, if configured.
    fn timeout(&self) -> Option<Duration> {
        None
    }

    /// Returns whether verbose output is enabled.
    fn is_verbose(&self) -> bool {
        false
    }

    /// Returns whether debug mode is enabled.
    fn is_debug(&self) -> bool {
        false
    }

    /// Validates the configuration.
    ///
    /// Returns Ok(()) if valid, or an error message describing the issue.
    fn validate(&self) -> Result<(), String> {
        Ok(())
    }
}

/// Trait for configurations that support file-based loading.
pub trait FileConfig: Config {
    /// Load configuration from a file path.
    fn from_file(path: &Path) -> Result<Self, String>
    where
        Self: Sized;

    /// Save configuration to a file path.
    fn to_file(&self, path: &Path) -> Result<(), String>;
}

/// Trait for configurations that can be merged.
pub trait MergeableConfig: Config {
    /// Merge another configuration into this one.
    ///
    /// Values from `other` override values in `self` where applicable.
    fn merge(&mut self, other: &Self);

    /// Create a new configuration by merging two configurations.
    fn merged(base: &Self, overlay: &Self) -> Self
    where
        Self: Clone,
    {
        let mut result = base.clone();
        result.merge(overlay);
        result
    }
}

/// Builder trait for constructing configurations.
pub trait ConfigBuilder {
    /// The configuration type this builder produces.
    type Config: Config;

    /// Build the configuration.
    fn build(self) -> Result<Self::Config, String>;
}
