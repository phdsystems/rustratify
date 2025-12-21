//! Basic Registry Example
//!
//! This example demonstrates the fundamental usage of the Registry
//! for provider registration and lookup.

use rustratify::prelude::*;
use std::any::Any;

/// A simple file processor provider
#[derive(Debug)]
struct TextProcessor {
    name: String,
}

impl TextProcessor {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
        }
    }
}

impl Provider for TextProcessor {
    fn name(&self) -> &str {
        &self.name
    }

    fn extensions(&self) -> &[&str] {
        &[".txt", ".md"]
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn main() {
    println!("=== Basic Registry Example ===\n");

    // Create a new registry
    let mut registry: Registry<dyn Provider> = Registry::new();

    println!("✓ Created empty registry");
    println!("  isEmpty: {}", registry.is_empty());
    println!("  length: {}\n", registry.len());

    // Register providers
    registry.register(Box::new(TextProcessor::new("text-processor")));
    registry.register(Box::new(TextProcessor::new("markdown-processor")));

    println!("✓ Registered 2 providers");
    println!("  Providers: {:?}\n", registry.names());

    // Lookup by name
    if let Some(provider) = registry.get("text-processor") {
        println!("✓ Found provider by name: {}", provider.name());
        println!("  Extensions: {:?}\n", provider.extensions());
    }

    // Find by file extension
    if let Some(provider) = registry.find("document.txt") {
        println!("✓ Found provider for 'document.txt'");
        println!("  Provider: {}", provider.name());
        println!("  Supports: {:?}\n", provider.extensions());
    }

    // Alternative: using convenience constructors
    println!("=== Using Convenience Constructors ===\n");

    let registry2 = Registry::with_provider(Box::new(TextProcessor::new("single")));
    println!("✓ Created registry with single provider");
    println!("  Provider: {}\n", registry2.get("single").unwrap().name());

    let providers: Vec<Box<dyn Provider>> = vec![
        Box::new(TextProcessor::new("provider-1")),
        Box::new(TextProcessor::new("provider-2")),
    ];
    let registry3 = Registry::from_providers(providers);
    println!("✓ Created registry from iterator");
    println!("  Providers: {:?}", registry3.names());
}
