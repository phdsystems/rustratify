//! Priority-based Provider Selection
//!
//! This example shows how to use provider priorities to control
//! which provider is selected when multiple match.

use rustratify::prelude::*;
use std::any::Any;

/// A processor with configurable priority
#[derive(Debug)]
struct ProcessorWithPriority {
    name: String,
    priority: i32,
}

impl ProcessorWithPriority {
    fn new(name: &str, priority: i32) -> Self {
        Self {
            name: name.to_string(),
            priority,
        }
    }
}

impl Provider for ProcessorWithPriority {
    fn name(&self) -> &str {
        &self.name
    }

    fn extensions(&self) -> &[&str] {
        &[".rs"] // All support .rs files
    }

    fn priority(&self) -> i32 {
        self.priority
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn main() {
    println!("=== Priority-based Provider Selection ===\n");

    let mut registry: Registry<dyn Provider> = Registry::new();

    // Register multiple providers that support the same file type
    // but with different priorities
    registry.register(Box::new(ProcessorWithPriority::new("basic-rust", 0)));
    registry.register(Box::new(ProcessorWithPriority::new("advanced-rust", 10)));
    registry.register(Box::new(ProcessorWithPriority::new("premium-rust", 100)));

    println!("Registered providers with priorities:");
    for provider in registry.providers() {
        println!(
            "  - {} (priority: {})",
            provider.name(),
            provider.priority()
        );
    }
    println!();

    // find() returns the first match (registration order)
    if let Some(provider) = registry.find("main.rs") {
        println!("✓ find('main.rs') returns first match:");
        println!(
            "  Provider: {} (priority: {})",
            provider.name(),
            provider.priority()
        );
        println!("  → Matches in registration order\n");
    }

    // find_best() returns the highest priority match
    if let Some(provider) = registry.find_best("main.rs") {
        println!("✓ find_best('main.rs') returns highest priority:");
        println!(
            "  Provider: {} (priority: {})",
            provider.name(),
            provider.priority()
        );
        println!("  → Selects premium-rust!\n");
    }

    // find_all() returns all matching providers
    let all_matches = registry.find_all("main.rs");
    println!(
        "✓ find_all('main.rs') returns all {} matches:",
        all_matches.len()
    );
    for provider in all_matches {
        println!(
            "  - {} (priority: {})",
            provider.name(),
            provider.priority()
        );
    }
    println!();

    // Use case: fallback strategy
    println!("=== Use Case: Fallback Strategy ===\n");

    let fallback_registry: Registry<dyn Provider> = Registry::new();

    match fallback_registry.find_best("config.rs") {
        Some(provider) => {
            println!("Using provider: {}", provider.name());
        }
        None => {
            println!("⚠ No provider found, using default processor");
            println!("  This demonstrates graceful degradation");
        }
    }
}
