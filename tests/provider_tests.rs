//! Provider trait tests for Rustratify
//!
//! Comprehensive tests for the Provider trait, extensions, and downcasting.

use rustratify::prelude::*;
use std::any::Any;
use std::path::Path;

// =============================================================================
// Test Providers
// =============================================================================

/// Basic provider for testing
#[derive(Debug, Clone, PartialEq)]
struct BasicProvider {
    name: String,
}

impl BasicProvider {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
        }
    }
}

impl Provider for BasicProvider {
    fn name(&self) -> &str {
        &self.name
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Provider with all options configured
#[derive(Debug, Clone)]
struct ConfiguredProvider {
    name: String,
    extensions: Vec<&'static str>,
    priority: i32,
}

impl ConfiguredProvider {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            extensions: vec![],
            priority: 0,
        }
    }

    fn with_extensions(mut self, exts: Vec<&'static str>) -> Self {
        self.extensions = exts;
        self
    }

    fn with_priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }
}

impl Provider for ConfiguredProvider {
    fn name(&self) -> &str {
        &self.name
    }

    fn extensions(&self) -> &[&str] {
        &self.extensions
    }

    fn priority(&self) -> i32 {
        self.priority
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Provider with custom supports logic
#[derive(Debug)]
struct CustomProvider {
    name: String,
    supported_patterns: Vec<String>,
}

impl CustomProvider {
    fn new(name: &str, patterns: Vec<&str>) -> Self {
        Self {
            name: name.to_string(),
            supported_patterns: patterns.iter().map(|s| s.to_string()).collect(),
        }
    }
}

impl Provider for CustomProvider {
    fn name(&self) -> &str {
        &self.name
    }

    fn supports(&self, key: &str) -> bool {
        self.supported_patterns
            .iter()
            .any(|p| key.contains(p))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

// =============================================================================
// Basic Provider Tests
// =============================================================================

#[test]
fn test_provider_name() {
    let provider = BasicProvider::new("test-provider");
    assert_eq!(provider.name(), "test-provider");
}

#[test]
fn test_provider_name_with_special_chars() {
    let provider = BasicProvider::new("test-provider_v2.0");
    assert_eq!(provider.name(), "test-provider_v2.0");
}

#[test]
fn test_provider_name_unicode() {
    let provider = BasicProvider::new("提供者");
    assert_eq!(provider.name(), "提供者");
}

#[test]
fn test_provider_default_extensions() {
    let provider = BasicProvider::new("test");
    assert!(provider.extensions().is_empty());
}

#[test]
fn test_provider_default_priority() {
    let provider = BasicProvider::new("test");
    assert_eq!(provider.priority(), 0);
}

#[test]
fn test_provider_default_supports_empty() {
    let provider = BasicProvider::new("test");
    // No extensions means no support by default
    assert!(!provider.supports("file.txt"));
}

// =============================================================================
// Configured Provider Tests
// =============================================================================

#[test]
fn test_provider_with_extensions() {
    let provider = ConfiguredProvider::new("test")
        .with_extensions(vec![".txt", ".md", ".rst"]);

    assert_eq!(provider.extensions(), &[".txt", ".md", ".rst"]);
}

#[test]
fn test_provider_supports_matching_extension() {
    let provider = ConfiguredProvider::new("test")
        .with_extensions(vec![".txt", ".md"]);

    assert!(provider.supports("document.txt"));
    assert!(provider.supports("README.md"));
}

#[test]
fn test_provider_supports_not_matching() {
    let provider = ConfiguredProvider::new("test")
        .with_extensions(vec![".txt", ".md"]);

    assert!(!provider.supports("code.rs"));
    assert!(!provider.supports("package.json"));
}

#[test]
fn test_provider_supports_full_path() {
    let provider = ConfiguredProvider::new("test")
        .with_extensions(vec![".txt"]);

    assert!(provider.supports("/home/user/documents/file.txt"));
    assert!(provider.supports("C:\\Users\\file.txt"));
    assert!(provider.supports("../relative/path.txt"));
}

#[test]
fn test_provider_supports_double_extension() {
    let provider = ConfiguredProvider::new("test")
        .with_extensions(vec![".test.js", ".spec.ts"]);

    assert!(provider.supports("component.test.js"));
    assert!(provider.supports("utils.spec.ts"));
    assert!(!provider.supports("file.js"));
}

#[test]
fn test_provider_with_priority() {
    let low = ConfiguredProvider::new("low").with_priority(1);
    let high = ConfiguredProvider::new("high").with_priority(100);
    let negative = ConfiguredProvider::new("negative").with_priority(-10);

    assert_eq!(low.priority(), 1);
    assert_eq!(high.priority(), 100);
    assert_eq!(negative.priority(), -10);
}

// =============================================================================
// Custom Supports Logic Tests
// =============================================================================

#[test]
fn test_custom_supports() {
    let provider = CustomProvider::new("test", vec!["node_modules", "vendor"]);

    assert!(provider.supports("node_modules/package/file.js"));
    assert!(provider.supports("vendor/lib/utils.php"));
    assert!(!provider.supports("src/main.rs"));
}

#[test]
fn test_custom_supports_partial_match() {
    let provider = CustomProvider::new("test", vec!["test"]);

    assert!(provider.supports("tests/unit.rs"));
    assert!(provider.supports("file.test.js"));
    assert!(provider.supports("test_utils.py"));
}

// =============================================================================
// supports_path Tests
// =============================================================================

#[test]
fn test_supports_path_unix() {
    let provider = ConfiguredProvider::new("test")
        .with_extensions(vec![".rs"]);

    let path = Path::new("/usr/src/lib.rs");
    assert!(provider.supports_path(path));
}

#[test]
fn test_supports_path_windows() {
    let provider = ConfiguredProvider::new("test")
        .with_extensions(vec![".rs"]);

    let path = Path::new("C:\\Projects\\main.rs");
    assert!(provider.supports_path(path));
}

#[test]
fn test_supports_path_relative() {
    let provider = ConfiguredProvider::new("test")
        .with_extensions(vec![".txt"]);

    let path = Path::new("./docs/readme.txt");
    assert!(provider.supports_path(path));
}

#[test]
fn test_supports_path_not_matching() {
    let provider = ConfiguredProvider::new("test")
        .with_extensions(vec![".rs"]);

    let path = Path::new("/home/user/file.py");
    assert!(!provider.supports_path(path));
}

// =============================================================================
// ProviderExt Downcast Tests
// =============================================================================

#[test]
fn test_provider_is_type() {
    let provider = BasicProvider::new("test");

    assert!(provider.is::<BasicProvider>());
    assert!(!provider.is::<ConfiguredProvider>());
}

#[test]
fn test_provider_downcast_ref_success() {
    let provider = BasicProvider::new("test");

    let downcast = provider.downcast_ref::<BasicProvider>();
    assert!(downcast.is_some());
    assert_eq!(downcast.unwrap().name, "test");
}

#[test]
fn test_provider_downcast_ref_failure() {
    let provider = BasicProvider::new("test");

    let downcast = provider.downcast_ref::<ConfiguredProvider>();
    assert!(downcast.is_none());
}

#[test]
fn test_provider_downcast_through_trait_object() {
    let provider: Box<dyn Provider> = Box::new(BasicProvider::new("boxed"));

    assert!(provider.is::<BasicProvider>());
    
    let downcast = provider.downcast_ref::<BasicProvider>();
    assert!(downcast.is_some());
    assert_eq!(downcast.unwrap().name, "boxed");
}

#[test]
fn test_provider_as_any() {
    let provider = ConfiguredProvider::new("test")
        .with_extensions(vec![".rs"])
        .with_priority(5);

    let any = provider.as_any();
    
    assert!(any.is::<ConfiguredProvider>());
    
    let concrete = any.downcast_ref::<ConfiguredProvider>();
    assert!(concrete.is_some());
    assert_eq!(concrete.unwrap().priority, 5);
}

// =============================================================================
// CloneableProvider Tests
// =============================================================================

#[test]
fn test_cloneable_provider_clone_box() {
    let provider = ConfiguredProvider::new("cloneable")
        .with_extensions(vec![".txt"])
        .with_priority(10);

    let boxed: Box<dyn CloneableProvider> = Box::new(provider);
    let cloned = boxed.clone_box();

    assert_eq!(boxed.name(), cloned.name());
    assert_eq!(boxed.priority(), cloned.priority());
}

#[test]
fn test_cloneable_provider_independence() {
    let provider = BasicProvider::new("original");
    let cloned = provider.clone();

    assert_eq!(provider, cloned);
    assert_eq!(provider.name(), cloned.name());
}

// =============================================================================
// Edge Cases
// =============================================================================

#[test]
fn test_provider_empty_name() {
    let provider = BasicProvider::new("");
    assert_eq!(provider.name(), "");
}

#[test]
fn test_provider_long_name() {
    let long_name = "a".repeat(1000);
    let provider = BasicProvider::new(&long_name);
    assert_eq!(provider.name().len(), 1000);
}

#[test]
fn test_provider_supports_empty_key() {
    let provider = ConfiguredProvider::new("test")
        .with_extensions(vec![".txt"]);

    assert!(!provider.supports(""));
}

#[test]
fn test_provider_extension_case_sensitivity() {
    let provider = ConfiguredProvider::new("test")
        .with_extensions(vec![".txt"]);

    // Extensions are case-sensitive by default
    assert!(provider.supports("file.txt"));
    assert!(!provider.supports("file.TXT")); // Won't match
}

#[test]
fn test_provider_multiple_extensions_order() {
    let provider = ConfiguredProvider::new("test")
        .with_extensions(vec![".a", ".b", ".c"]);

    // All should be supported regardless of order
    assert!(provider.supports("file.a"));
    assert!(provider.supports("file.b"));
    assert!(provider.supports("file.c"));
}

// =============================================================================
// Provider with Trait Object Tests
// =============================================================================

#[test]
fn test_provider_vec_of_trait_objects() {
    let providers: Vec<Box<dyn Provider>> = vec![
        Box::new(BasicProvider::new("a")),
        Box::new(ConfiguredProvider::new("b").with_priority(5)),
        Box::new(BasicProvider::new("c")),
    ];

    assert_eq!(providers.len(), 3);
    assert_eq!(providers[0].name(), "a");
    assert_eq!(providers[1].priority(), 5);
    assert_eq!(providers[2].name(), "c");
}

#[test]
fn test_provider_find_with_predicate() {
    let providers: Vec<Box<dyn Provider>> = vec![
        Box::new(ConfiguredProvider::new("low").with_priority(1)),
        Box::new(ConfiguredProvider::new("high").with_priority(10)),
        Box::new(ConfiguredProvider::new("medium").with_priority(5)),
    ];

    let highest = providers.iter().max_by_key(|p| p.priority());
    assert!(highest.is_some());
    assert_eq!(highest.unwrap().name(), "high");
}
