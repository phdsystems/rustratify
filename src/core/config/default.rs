//! Default configuration implementation (L4: Core).

use crate::core::config::traits::Config;
use std::time::Duration;

/// A simple default configuration implementation.
#[derive(Debug, Clone, Default)]
pub struct DefaultConfig {
    /// Configuration name
    pub name: String,
    /// Timeout duration
    pub timeout: Option<Duration>,
    /// Verbose output flag
    pub verbose: bool,
    /// Debug mode flag
    pub debug: bool,
}

impl DefaultConfig {
    /// Create a new default configuration.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the configuration name.
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// Set the timeout duration.
    pub fn with_timeout(mut self, duration: Duration) -> Self {
        self.timeout = Some(duration);
        self
    }

    /// Set the timeout in milliseconds.
    pub fn with_timeout_millis(mut self, ms: u64) -> Self {
        self.timeout = Some(Duration::from_millis(ms));
        self
    }

    /// Enable verbose output.
    pub fn verbose(mut self) -> Self {
        self.verbose = true;
        self
    }

    /// Enable debug mode.
    pub fn debug(mut self) -> Self {
        self.debug = true;
        self
    }
}

impl Config for DefaultConfig {
    fn name(&self) -> &str {
        if self.name.is_empty() {
            "default"
        } else {
            &self.name
        }
    }

    fn timeout(&self) -> Option<Duration> {
        self.timeout
    }

    fn is_verbose(&self) -> bool {
        self.verbose
    }

    fn is_debug(&self) -> bool {
        self.debug
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = DefaultConfig::new()
            .with_name("test")
            .with_timeout_millis(5000)
            .verbose();

        assert_eq!(config.name(), "test");
        assert_eq!(config.timeout(), Some(Duration::from_millis(5000)));
        assert!(config.is_verbose());
        assert!(!config.is_debug());
    }

    #[test]
    fn test_config_validation() {
        let config = DefaultConfig::new();
        assert!(config.validate().is_ok());
    }

    #[derive(Debug, Clone)]
    struct CustomConfig {
        max_workers: u32,
    }

    impl Config for CustomConfig {
        fn name(&self) -> &str {
            "custom"
        }

        fn validate(&self) -> Result<(), String> {
            if self.max_workers == 0 {
                Err("max_workers must be greater than 0".to_string())
            } else {
                Ok(())
            }
        }
    }

    #[test]
    fn test_custom_config_validation() {
        let valid = CustomConfig { max_workers: 4 };
        assert!(valid.validate().is_ok());

        let invalid = CustomConfig { max_workers: 0 };
        assert!(invalid.validate().is_err());
    }
}
