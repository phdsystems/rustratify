//! Custom Configuration Example
//!
//! Shows how to implement custom configuration types using the Config trait.

use rustratify::prelude::*;
use std::time::Duration;

/// Custom configuration for a hypothetical task runner
#[derive(Debug, Clone)]
struct TaskRunnerConfig {
    name: String,
    max_workers: u32,
    timeout: Option<Duration>,
    retry_count: u32,
    verbose: bool,
}

impl Default for TaskRunnerConfig {
    fn default() -> Self {
        Self {
            name: "default-runner".to_string(),
            max_workers: 4,
            timeout: Some(Duration::from_secs(30)),
            retry_count: 3,
            verbose: false,
        }
    }
}

impl Config for TaskRunnerConfig {
    fn name(&self) -> &str {
        &self.name
    }

    fn timeout(&self) -> Option<Duration> {
        self.timeout
    }

    fn is_verbose(&self) -> bool {
        self.verbose
    }

    fn validate(&self) -> Result<(), String> {
        if self.max_workers == 0 {
            return Err("max_workers must be greater than 0".to_string());
        }
        if self.retry_count > 10 {
            return Err("retry_count should not exceed 10".to_string());
        }
        Ok(())
    }
}

impl TaskRunnerConfig {
    fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Default::default()
        }
    }

    fn with_workers(mut self, workers: u32) -> Self {
        self.max_workers = workers;
        self
    }

    fn with_timeout(mut self, duration: Duration) -> Self {
        self.timeout = Some(duration);
        self
    }

    fn with_retries(mut self, count: u32) -> Self {
        self.retry_count = count;
        self
    }

    fn verbose(mut self) -> Self {
        self.verbose = true;
        self
    }
}

fn main() {
    println!("=== Custom Configuration Example ===\n");

    // Using default configuration
    let default_config = TaskRunnerConfig::default();
    println!("Default Configuration:");
    println!("  Name: {}", default_config.name());
    println!("  Workers: {}", default_config.max_workers);
    println!("  Timeout: {:?}", default_config.timeout());
    println!("  Retries: {}", default_config.retry_count);
    println!("  Verbose: {}", default_config.is_verbose());
    println!("  Valid: {}\n", default_config.validate().is_ok());

    // Using builder pattern
    let custom_config = TaskRunnerConfig::new("my-runner")
        .with_workers(8)
        .with_timeout(Duration::from_secs(60))
        .with_retries(5)
        .verbose();

    println!("Custom Configuration:");
    println!("  Name: {}", custom_config.name());
    println!("  Workers: {}", custom_config.max_workers);
    println!("  Timeout: {:?}", custom_config.timeout());
    println!("  Retries: {}", custom_config.retry_count);
    println!("  Verbose: {}", custom_config.is_verbose());
    println!("  Valid: {}\n", custom_config.validate().is_ok());

    // Validation example
    println!("=== Validation Example ===\n");

    let invalid_config = TaskRunnerConfig::new("invalid").with_workers(0); // Invalid!

    match invalid_config.validate() {
        Ok(()) => println!("✓ Configuration is valid"),
        Err(msg) => println!("✗ Configuration is invalid: {}", msg),
    }

    // Using DefaultConfig from rustratify
    println!("\n=== Using DefaultConfig ===\n");

    let default = DefaultConfig::new()
        .with_name("example")
        .with_timeout(Duration::from_secs(10))
        .verbose();

    println!("DefaultConfig:");
    println!("  Name: {}", default.name());
    println!("  Timeout: {:?}", default.timeout());
    println!("  Verbose: {}", default.is_verbose());
    println!("  Debug: {}", default.is_debug());
}
