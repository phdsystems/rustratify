//! Custom Configuration Example (using rustboot-config)
//!
//! Shows how to define and load configuration using the rustboot-config integration.

use rustratify::prelude::*;
use serde::Deserialize;

/// Custom configuration for a hypothetical task runner
// Deriving Mergeable is automatic if we have Deserialize + Default
#[derive(Debug, Deserialize, Clone)]
struct TaskRunnerConfig {
    name: String,
    max_workers: u32,
    timeout_secs: u64,
    retry_count: u32,
    verbose: bool,
}

impl Default for TaskRunnerConfig {
    fn default() -> Self {
        Self {
            name: "default-runner".to_string(),
            max_workers: 4,
            timeout_secs: 30,
            retry_count: 3,
            verbose: false,
        }
    }
}

// Since TaskRunnerConfig implies Deserialize + Default, it implements Mergeable automatically via blanket impl in rustboot-config

fn main() -> ConfigResult<()> {
    println!("=== Custom Configuration Example ===\n");

    // 1. Manually created config
    let default = TaskRunnerConfig::default();
    println!("Default Config: {:?}", default);

    // 2. Load from sources using ConfigLoader
    // Note: We need a TaskRunnerConfig instance to start with, usually default
    println!("\nLoading Config...");
    
    // In a real app we might load files, here we simulate env vars or rely on defaults
    // We demonstrate loading from Env (which will be empty but works)
    
    // We can use the ConfigLoader to load into our struct type
    let loaded: TaskRunnerConfig = ConfigLoader::new()
        .load(EnvSource::new(Some("RUSTBOOT_EXAMPLE_".to_string())))? 
        .build();

    println!("Loaded Config: {:?}", loaded);

    Ok(())
}
