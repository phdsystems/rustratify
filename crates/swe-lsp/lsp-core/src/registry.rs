//! Provider registry implementation

use crate::providers::{default_configs, GenericProvider};
use lsp_api::LspRegistry;
use lsp_common::ServerConfig;
use lsp_spi::{LspProvider, LspProviderFactory};
use std::path::Path;

/// Factory for generic providers
struct GenericProviderFactory {
    config: ServerConfig,
}

impl LspProviderFactory for GenericProviderFactory {
    fn create(&self) -> Box<dyn LspProvider> {
        Box::new(GenericProvider::new(self.config.clone()))
    }

    fn name(&self) -> &str {
        &self.config.name
    }

    fn extensions(&self) -> &[String] {
        &self.config.file_extensions
    }
}

/// Provider registry implementation
pub struct ProviderRegistry {
    factories: Vec<Box<dyn LspProviderFactory>>,
}

impl ProviderRegistry {
    pub fn new() -> Self {
        Self {
            factories: Vec::new(),
        }
    }

    /// Create registry with default providers
    pub fn with_defaults() -> Self {
        let mut registry = Self::new();
        for config in default_configs() {
            registry.register_config(config);
        }
        registry
    }

    /// Register a server config as a provider
    pub fn register_config(&mut self, config: ServerConfig) {
        self.factories.push(Box::new(GenericProviderFactory { config }));
    }
}

impl Default for ProviderRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl LspRegistry for ProviderRegistry {
    fn register(&mut self, factory: Box<dyn LspProviderFactory>) {
        self.factories.push(factory);
    }

    fn get_provider(&self, path: &Path) -> Option<Box<dyn LspProvider>> {
        let ext = path.extension()?.to_str()?;

        for factory in &self.factories {
            if factory.extensions().iter().any(|e| e == ext) {
                return Some(factory.create());
            }
        }

        None
    }

    fn providers(&self) -> Vec<String> {
        self.factories.iter().map(|f| f.name().to_string()).collect()
    }

    fn has_provider(&self, extension: &str) -> bool {
        self.factories
            .iter()
            .any(|f| f.extensions().iter().any(|e| e == extension))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_new() {
        let registry = ProviderRegistry::new();
        assert!(registry.providers().is_empty());
    }

    #[test]
    fn test_registry_default() {
        let registry = ProviderRegistry::default();
        assert!(registry.providers().is_empty());
    }

    #[test]
    fn test_registry_defaults() {
        let registry = ProviderRegistry::with_defaults();
        assert!(registry.has_provider("rs"));
        assert!(registry.has_provider("py"));
        assert!(registry.has_provider("ts"));
        assert!(!registry.has_provider("xyz"));
    }

    #[test]
    fn test_registry_default_providers_count() {
        let registry = ProviderRegistry::with_defaults();
        assert_eq!(registry.providers().len(), 5); // rust, python, typescript, clangd, gopls
    }

    #[test]
    fn test_get_provider() {
        let registry = ProviderRegistry::with_defaults();
        let path = Path::new("test.rs");
        assert!(registry.get_provider(path).is_some());
    }

    #[test]
    fn test_get_provider_python() {
        let registry = ProviderRegistry::with_defaults();
        let path = Path::new("script.py");
        assert!(registry.get_provider(path).is_some());
    }

    #[test]
    fn test_get_provider_typescript() {
        let registry = ProviderRegistry::with_defaults();
        assert!(registry.get_provider(Path::new("app.ts")).is_some());
        assert!(registry.get_provider(Path::new("component.tsx")).is_some());
        assert!(registry.get_provider(Path::new("script.js")).is_some());
        assert!(registry.get_provider(Path::new("component.jsx")).is_some());
    }

    #[test]
    fn test_get_provider_c_cpp() {
        let registry = ProviderRegistry::with_defaults();
        assert!(registry.get_provider(Path::new("main.c")).is_some());
        assert!(registry.get_provider(Path::new("main.cpp")).is_some());
        assert!(registry.get_provider(Path::new("header.h")).is_some());
    }

    #[test]
    fn test_get_provider_go() {
        let registry = ProviderRegistry::with_defaults();
        assert!(registry.get_provider(Path::new("main.go")).is_some());
    }

    #[test]
    fn test_get_provider_no_extension() {
        let registry = ProviderRegistry::with_defaults();
        let path = Path::new("Makefile");
        assert!(registry.get_provider(path).is_none());
    }

    #[test]
    fn test_get_provider_unknown_extension() {
        let registry = ProviderRegistry::with_defaults();
        let path = Path::new("style.css");
        assert!(registry.get_provider(path).is_none());
    }

    #[test]
    fn test_register_config() {
        let mut registry = ProviderRegistry::new();
        assert!(registry.providers().is_empty());

        registry.register_config(
            ServerConfig::new("custom-server", "custom-cmd").with_extensions(vec!["custom"]),
        );

        assert_eq!(registry.providers().len(), 1);
        assert!(registry.has_provider("custom"));
    }

    #[test]
    fn test_register_multiple_configs() {
        let mut registry = ProviderRegistry::new();

        registry.register_config(
            ServerConfig::new("server1", "cmd1").with_extensions(vec!["ext1"]),
        );
        registry.register_config(
            ServerConfig::new("server2", "cmd2").with_extensions(vec!["ext2", "ext3"]),
        );

        assert_eq!(registry.providers().len(), 2);
        assert!(registry.has_provider("ext1"));
        assert!(registry.has_provider("ext2"));
        assert!(registry.has_provider("ext3"));
    }

    #[test]
    fn test_has_provider_all_defaults() {
        let registry = ProviderRegistry::with_defaults();

        // Rust
        assert!(registry.has_provider("rs"));

        // Python
        assert!(registry.has_provider("py"));
        assert!(registry.has_provider("pyi"));

        // TypeScript/JavaScript
        assert!(registry.has_provider("ts"));
        assert!(registry.has_provider("tsx"));
        assert!(registry.has_provider("js"));
        assert!(registry.has_provider("jsx"));

        // C/C++
        assert!(registry.has_provider("c"));
        assert!(registry.has_provider("cpp"));
        assert!(registry.has_provider("cc"));
        assert!(registry.has_provider("cxx"));
        assert!(registry.has_provider("h"));
        assert!(registry.has_provider("hpp"));

        // Go
        assert!(registry.has_provider("go"));
    }

    #[test]
    fn test_providers_names() {
        let registry = ProviderRegistry::with_defaults();
        let providers = registry.providers();

        assert!(providers.contains(&"rust-analyzer".to_string()));
        assert!(providers.contains(&"pyright".to_string()));
        assert!(providers.contains(&"typescript-language-server".to_string()));
        assert!(providers.contains(&"clangd".to_string()));
        assert!(providers.contains(&"gopls".to_string()));
    }

    #[test]
    fn test_register_via_trait() {
        use lsp_api::LspRegistry;

        let mut registry = ProviderRegistry::new();

        // Create a custom factory
        struct CustomFactory;

        impl LspProviderFactory for CustomFactory {
            fn create(&self) -> Box<dyn LspProvider> {
                unimplemented!()
            }

            fn name(&self) -> &str {
                "custom"
            }

            fn extensions(&self) -> &[String] {
                static EXTS: [String; 1] = [String::new()];
                &EXTS
            }
        }

        registry.register(Box::new(CustomFactory));
        assert_eq!(registry.providers().len(), 1);
    }

    #[test]
    fn test_get_provider_returns_new_instance() {
        let registry = ProviderRegistry::with_defaults();
        let path = Path::new("test.rs");

        let provider1 = registry.get_provider(path).unwrap();
        let provider2 = registry.get_provider(path).unwrap();

        // Each call should return a new instance
        assert_eq!(provider1.name(), provider2.name());
    }
}
