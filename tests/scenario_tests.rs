//! Scenario tests for Rustratify
//!
//! Real-world usage scenarios demonstrating SEA patterns.

use rustratify::prelude::*;
use futures::StreamExt;
use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

// =============================================================================
// Scenario 1: Plugin System
// =============================================================================

#[derive(Debug)]
struct Plugin {
    name: String,
    version: String,
    extensions: Vec<&'static str>,
    priority: i32,
}

impl Plugin {
    fn new(name: &str, version: &str, extensions: Vec<&'static str>) -> Self {
        Self {
            name: name.to_string(),
            version: version.to_string(),
            extensions,
            priority: 0,
        }
    }

    fn with_priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }
}

impl Provider for Plugin {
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

#[test]
fn test_plugin_system_scenario() {
    // Create plugin registry
    let mut registry: Registry<dyn Provider> = Registry::new();

    // Register core plugins
    registry.register(Box::new(Plugin::new("json-parser", "1.0.0", vec![".json"])));
    registry.register(Box::new(Plugin::new("yaml-parser", "1.2.0", vec![".yaml", ".yml"])));
    registry.register(Box::new(Plugin::new("toml-parser", "0.9.0", vec![".toml"])));

    // Register third-party plugins with lower priority
    registry.register(Box::new(
        Plugin::new("json-parser-community", "2.0.0", vec![".json"]).with_priority(-1)
    ));

    // File routing
    let files = vec![
        "config.json",
        "settings.yaml",
        "Cargo.toml",
        "unknown.xml",
    ];

    let mut routing: HashMap<&str, Option<&str>> = HashMap::new();
    for file in files {
        let provider = registry.find_best(file);
        routing.insert(file, provider.map(|p| p.name()));
    }

    assert_eq!(routing.get("config.json"), Some(&Some("json-parser")));
    assert_eq!(routing.get("settings.yaml"), Some(&Some("yaml-parser")));
    assert_eq!(routing.get("Cargo.toml"), Some(&Some("toml-parser")));
    assert_eq!(routing.get("unknown.xml"), Some(&None));
}

// =============================================================================
// Scenario 2: Multi-Tenant Service Provider
// =============================================================================

#[derive(Debug)]
struct TenantProvider {
    tenant_id: String,
    name: String,
    features: Vec<String>,
}

impl TenantProvider {
    fn new(tenant_id: &str, name: &str, features: Vec<&str>) -> Self {
        Self {
            tenant_id: tenant_id.to_string(),
            name: name.to_string(),
            features: features.iter().map(|s| s.to_string()).collect(),
        }
    }

    fn has_feature(&self, feature: &str) -> bool {
        self.features.iter().any(|f| f == feature)
    }
}

impl Provider for TenantProvider {
    fn name(&self) -> &str {
        &self.name
    }

    fn supports(&self, key: &str) -> bool {
        key.starts_with(&self.tenant_id)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[test]
fn test_multi_tenant_scenario() {
    let mut registry: Registry<dyn Provider> = Registry::new();

    // Register tenant providers
    registry.register(Box::new(TenantProvider::new(
        "tenant-a",
        "Tenant A Service",
        vec!["analytics", "reporting"],
    )));
    registry.register(Box::new(TenantProvider::new(
        "tenant-b",
        "Tenant B Service",
        vec!["analytics", "api-access", "premium-support"],
    )));

    // Route requests to tenant providers
    let request_a = "tenant-a:get-report";
    let request_b = "tenant-b:api-call";
    let request_unknown = "tenant-c:some-action";

    let provider_a = registry.find(request_a);
    assert!(provider_a.is_some());
    assert_eq!(provider_a.unwrap().name(), "Tenant A Service");

    let provider_b = registry.find(request_b);
    assert!(provider_b.is_some());
    
    // Check features through downcast
    let tenant_b = provider_b.unwrap().downcast_ref::<TenantProvider>();
    assert!(tenant_b.is_some());
    assert!(tenant_b.unwrap().has_feature("premium-support"));

    let provider_unknown = registry.find(request_unknown);
    assert!(provider_unknown.is_none());
}

// =============================================================================
// Scenario 3: Document Processor Pipeline
// =============================================================================

#[derive(Debug, Clone)]
enum ProcessingEvent {
    Started { doc_id: String },
    Stage { doc_id: String, stage: String, progress: u32 },
    Completed { doc_id: String, output: String },
    Failed { doc_id: String, error: String },
}

#[derive(Debug)]
struct DocumentProcessor {
    name: String,
    supported_formats: Vec<&'static str>,
}

impl DocumentProcessor {
    fn new(name: &str, formats: Vec<&'static str>) -> Self {
        Self {
            name: name.to_string(),
            supported_formats: formats,
        }
    }
}

impl Provider for DocumentProcessor {
    fn name(&self) -> &str {
        &self.name
    }

    fn extensions(&self) -> &[&str] {
        &self.supported_formats
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[tokio::test]
async fn test_document_processing_pipeline() {
    // Setup registry
    let mut registry: Registry<dyn Provider> = Registry::new();
    registry.register(Box::new(DocumentProcessor::new("pdf-processor", vec![".pdf"])));
    registry.register(Box::new(DocumentProcessor::new("word-processor", vec![".docx", ".doc"])));
    registry.register(Box::new(DocumentProcessor::new("text-processor", vec![".txt", ".md"])));

    // Setup event stream
    let (sender, stream) = create_stream::<ProcessingEvent>();

    // Simulate document processing
    let docs = vec!["report.pdf", "notes.txt", "contract.docx"];
    
    for doc in docs {
        if let Some(processor) = registry.find(doc) {
            let doc_id = doc.to_string();
            
            sender.send(ProcessingEvent::Started { 
                doc_id: doc_id.clone() 
            }).await.unwrap();
            
            sender.send(ProcessingEvent::Stage { 
                doc_id: doc_id.clone(), 
                stage: "parsing".to_string(), 
                progress: 50 
            }).await.unwrap();
            
            sender.send(ProcessingEvent::Completed { 
                doc_id: doc_id.clone(), 
                output: format!("Processed by {}", processor.name())
            }).await.unwrap();
        }
    }
    drop(sender);

    // Collect and verify events
    let events: Vec<ProcessingEvent> = stream.collect().await;
    
    // Should have 3 docs * 3 events each = 9 events
    assert_eq!(events.len(), 9);

    // Count completed events
    let completed: Vec<_> = events.iter()
        .filter(|e| matches!(e, ProcessingEvent::Completed { .. }))
        .collect();
    assert_eq!(completed.len(), 3);
}

// =============================================================================
// Scenario 4: Feature Flag System
// =============================================================================

#[derive(Debug)]
struct FeatureProvider {
    name: String,
    feature_flag: String,
    enabled: bool,
}

impl FeatureProvider {
    fn new(name: &str, feature: &str, enabled: bool) -> Self {
        Self {
            name: name.to_string(),
            feature_flag: feature.to_string(),
            enabled,
        }
    }
}

impl Provider for FeatureProvider {
    fn name(&self) -> &str {
        &self.name
    }

    fn supports(&self, key: &str) -> bool {
        self.enabled && key == self.feature_flag
    }

    fn priority(&self) -> i32 {
        if self.enabled { 1 } else { 0 }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[test]
fn test_feature_flag_scenario() {
    let mut registry: Registry<dyn Provider> = Registry::new();

    // Register feature implementations
    registry.register(Box::new(FeatureProvider::new(
        "new-dashboard", "feature:dashboard-v2", true
    )));
    registry.register(Box::new(FeatureProvider::new(
        "legacy-dashboard", "feature:dashboard", true
    )));
    registry.register(Box::new(FeatureProvider::new(
        "beta-analytics", "feature:analytics-v2", false // disabled
    )));

    // Check feature availability
    assert!(registry.find("feature:dashboard-v2").is_some());
    assert!(registry.find("feature:dashboard").is_some());
    assert!(registry.find("feature:analytics-v2").is_none()); // disabled

    // Find all dashboard providers (for fallback logic)
    let dashboards = registry.find_all("feature:dashboard-v2");
    assert!(!dashboards.is_empty());
}

// =============================================================================
// Scenario 5: Registry with Shared State
// =============================================================================

#[derive(Debug)]
struct StatefulProvider {
    name: String,
    counter: Arc<RwLock<u32>>,
}

impl StatefulProvider {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            counter: Arc::new(RwLock::new(0)),
        }
    }

    fn increment(&self) -> u32 {
        let mut counter = self.counter.write().unwrap();
        *counter += 1;
        *counter
    }

    fn count(&self) -> u32 {
        *self.counter.read().unwrap()
    }
}

impl Provider for StatefulProvider {
    fn name(&self) -> &str {
        &self.name
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[test]
fn test_shared_state_scenario() {
    let mut registry: Registry<dyn Provider> = Registry::new();

    let provider = Box::new(StatefulProvider::new("counter"));
    registry.register(provider);

    // Get provider and modify state
    if let Some(p) = registry.get("counter") {
        if let Some(stateful) = p.downcast_ref::<StatefulProvider>() {
            assert_eq!(stateful.count(), 0);
            stateful.increment();
            stateful.increment();
            assert_eq!(stateful.count(), 2);
        }
    }

    // State should persist
    if let Some(p) = registry.get("counter") {
        if let Some(stateful) = p.downcast_ref::<StatefulProvider>() {
            assert_eq!(stateful.count(), 2);
        }
    }
}

// =============================================================================
// Scenario 6: Dynamic Provider Loading
// =============================================================================

#[test]
fn test_dynamic_loading_scenario() {
    let mut registry: Registry<dyn Provider> = Registry::new();

    // Initial plugins
    registry.register(Box::new(Plugin::new("core", "1.0.0", vec![".core"])));

    assert_eq!(registry.len(), 1);

    // Load additional plugins at runtime
    let additional_plugins = vec![
        Plugin::new("plugin-a", "1.0.0", vec![".pa"]),
        Plugin::new("plugin-b", "2.0.0", vec![".pb"]),
    ];

    for plugin in additional_plugins {
        registry.register(Box::new(plugin));
    }

    assert_eq!(registry.len(), 3);

    // Hot-reload: replace existing plugin
    registry.remove("plugin-a");
    registry.register(Box::new(Plugin::new("plugin-a", "1.1.0", vec![".pa", ".pax"])));

    assert_eq!(registry.len(), 3);

    // Verify new version
    let plugin = registry.find("file.pax");
    assert!(plugin.is_some());
    
    if let Some(p) = plugin.unwrap().downcast_ref::<Plugin>() {
        assert_eq!(p.version, "1.1.0");
    }
}

// =============================================================================
// Scenario 7: Fallback Chain
// =============================================================================

#[test]
fn test_fallback_chain_scenario() {
    let mut registry: Registry<dyn Provider> = Registry::new();

    // Primary providers
    registry.register(Box::new(
        Plugin::new("primary-json", "1.0.0", vec![".json"]).with_priority(100)
    ));
    
    // Secondary (fallback)
    registry.register(Box::new(
        Plugin::new("fallback-json", "1.0.0", vec![".json"]).with_priority(50)
    ));
    
    // Tertiary (last resort)
    registry.register(Box::new(
        Plugin::new("generic-parser", "1.0.0", vec![".json", ".yaml", ".toml"]).with_priority(1)
    ));

    // Best provider should be primary
    let best = registry.find_best("config.json");
    assert!(best.is_some());
    assert_eq!(best.unwrap().name(), "primary-json");

    // All providers that can handle it
    let all = registry.find_all("config.json");
    assert_eq!(all.len(), 3);

    // Manual fallback chain
    let chain: Vec<&str> = all.iter()
        .map(|p| p.name())
        .collect();
    
    // Verify we can iterate through fallbacks
    assert!(chain.contains(&"primary-json"));
    assert!(chain.contains(&"fallback-json"));
    assert!(chain.contains(&"generic-parser"));
}

// =============================================================================
// Scenario 8: Category-Based Providers
// =============================================================================

#[derive(Debug)]
struct CategoryProvider {
    name: String,
    category: String,
    subcategory: Option<String>,
}

impl CategoryProvider {
    fn new(name: &str, category: &str) -> Self {
        Self {
            name: name.to_string(),
            category: category.to_string(),
            subcategory: None,
        }
    }

    fn with_subcategory(mut self, subcategory: &str) -> Self {
        self.subcategory = Some(subcategory.to_string());
        self
    }
}

impl Provider for CategoryProvider {
    fn name(&self) -> &str {
        &self.name
    }

    fn supports(&self, key: &str) -> bool {
        let parts: Vec<&str> = key.split(':').collect();
        if parts.is_empty() {
            return false;
        }

        if parts[0] != self.category {
            return false;
        }

        // If key has subcategory, only match if this provider has matching subcategory
        if parts.len() > 1 {
            match &self.subcategory {
                Some(sub) => parts[1] == sub,
                None => false, // General providers don't match specific subcategory requests
            }
        } else {
            // Key has no subcategory, match general providers only
            self.subcategory.is_none()
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[test]
fn test_category_routing_scenario() {
    let mut registry: Registry<dyn Provider> = Registry::new();

    registry.register(Box::new(CategoryProvider::new("image-general", "image")));
    registry.register(Box::new(
        CategoryProvider::new("image-png", "image").with_subcategory("png")
    ));
    registry.register(Box::new(CategoryProvider::new("video-general", "video")));

    // General image request
    let general_image = registry.find("image");
    assert!(general_image.is_some());

    // Specific PNG handler
    let png = registry.find("image:png");
    assert!(png.is_some());
    assert_eq!(png.unwrap().name(), "image-png");

    // Video request
    let video = registry.find("video");
    assert!(video.is_some());
    assert_eq!(video.unwrap().name(), "video-general");

    // Unknown category
    let audio = registry.find("audio");
    assert!(audio.is_none());
}
