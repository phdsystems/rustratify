//! LSP API - Public interface for LSP functionality

use async_trait::async_trait;
use lsp_common::{
    CompletionItem, Diagnostic, DocumentSymbol, Hover, Location, LspError, Position, ServerConfig,
    TextEdit,
};
use lsp_spi::{LspProvider, LspProviderFactory};
use std::path::Path;

/// Main LSP service interface
///
/// This is the primary interface for interacting with language servers.
/// It abstracts away the complexity of managing multiple language servers
/// and provides a unified API for code intelligence features.
#[async_trait]
pub trait LspService: Send + Sync {
    /// Open a document for editing
    async fn open_document(
        &self,
        path: &Path,
        language_id: &str,
        text: &str,
    ) -> Result<(), LspError>;

    /// Update document content
    async fn update_document(&self, path: &Path, text: &str) -> Result<(), LspError>;

    /// Close a document
    async fn close_document(&self, path: &Path) -> Result<(), LspError>;

    /// Get completions at a position
    async fn completions(
        &self,
        path: &Path,
        position: Position,
    ) -> Result<Vec<CompletionItem>, LspError>;

    /// Get hover information
    async fn hover(&self, path: &Path, position: Position) -> Result<Option<Hover>, LspError>;

    /// Go to definition
    async fn goto_definition(
        &self,
        path: &Path,
        position: Position,
    ) -> Result<Vec<Location>, LspError>;

    /// Find all references
    async fn find_references(
        &self,
        path: &Path,
        position: Position,
    ) -> Result<Vec<Location>, LspError>;

    /// Get document symbols (outline)
    async fn document_symbols(&self, path: &Path) -> Result<Vec<DocumentSymbol>, LspError>;

    /// Format document
    async fn format(&self, path: &Path) -> Result<Vec<TextEdit>, LspError>;

    /// Get diagnostics for a document
    async fn diagnostics(&self, path: &Path) -> Vec<Diagnostic>;

    /// Check if LSP is available for a file
    fn is_available(&self, path: &Path) -> bool;

    /// Get active server names
    async fn active_servers(&self) -> Vec<String>;

    /// Shutdown all servers
    async fn shutdown(&self) -> Result<(), LspError>;
}

/// Registry for LSP providers
///
/// Register provider factories to enable support for different language servers.
pub trait LspRegistry: Send + Sync {
    /// Register a provider factory
    fn register(&mut self, factory: Box<dyn LspProviderFactory>);

    /// Get a provider for a file
    fn get_provider(&self, path: &Path) -> Option<Box<dyn LspProvider>>;

    /// List all registered provider names
    fn providers(&self) -> Vec<String>;

    /// Check if a provider exists for the given extension
    fn has_provider(&self, extension: &str) -> bool;
}

/// Builder for configuring LSP service
pub trait LspServiceBuilder {
    /// Set workspace root
    fn workspace(self, path: &Path) -> Self;

    /// Add a server configuration
    fn with_server(self, config: ServerConfig) -> Self;

    /// Enable default servers
    fn with_defaults(self) -> Self;

    /// Build the LSP service
    fn build(self) -> Box<dyn LspService>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    // Mock implementations for testing trait definitions

    /// Mock provider for testing LspRegistry
    struct MockProvider {
        name: String,
        extensions: Vec<String>,
    }

    #[async_trait]
    impl LspProvider for MockProvider {
        fn name(&self) -> &str {
            &self.name
        }

        fn extensions(&self) -> &[String] {
            &self.extensions
        }

        async fn start(&mut self) -> Result<(), LspError> {
            Ok(())
        }

        async fn initialize(
            &mut self,
            _workspace_root: &Path,
        ) -> Result<lsp_common::ServerCapabilities, LspError> {
            Ok(lsp_common::ServerCapabilities::default())
        }

        async fn shutdown(&mut self) -> Result<(), LspError> {
            Ok(())
        }

        fn is_running(&self) -> bool {
            true
        }

        async fn did_open(
            &mut self,
            _uri: &str,
            _language_id: &str,
            _version: i32,
            _text: &str,
        ) -> Result<(), LspError> {
            Ok(())
        }

        async fn did_change(
            &mut self,
            _uri: &str,
            _version: i32,
            _text: &str,
        ) -> Result<(), LspError> {
            Ok(())
        }

        async fn did_close(&mut self, _uri: &str) -> Result<(), LspError> {
            Ok(())
        }

        async fn completion(
            &mut self,
            _uri: &str,
            _position: Position,
        ) -> Result<Vec<CompletionItem>, LspError> {
            Ok(vec![])
        }

        async fn hover(
            &mut self,
            _uri: &str,
            _position: Position,
        ) -> Result<Option<Hover>, LspError> {
            Ok(None)
        }

        async fn goto_definition(
            &mut self,
            _uri: &str,
            _position: Position,
        ) -> Result<Vec<Location>, LspError> {
            Ok(vec![])
        }

        async fn find_references(
            &mut self,
            _uri: &str,
            _position: Position,
        ) -> Result<Vec<Location>, LspError> {
            Ok(vec![])
        }

        async fn document_symbols(&mut self, _uri: &str) -> Result<Vec<DocumentSymbol>, LspError> {
            Ok(vec![])
        }

        async fn format(&mut self, _uri: &str) -> Result<Vec<TextEdit>, LspError> {
            Ok(vec![])
        }

        async fn get_diagnostics(&self, _uri: &str) -> Vec<Diagnostic> {
            vec![]
        }
    }

    /// Mock provider factory
    struct MockProviderFactory {
        name: String,
        extensions: Vec<String>,
    }

    impl LspProviderFactory for MockProviderFactory {
        fn create(&self) -> Box<dyn LspProvider> {
            Box::new(MockProvider {
                name: self.name.clone(),
                extensions: self.extensions.clone(),
            })
        }

        fn name(&self) -> &str {
            &self.name
        }

        fn extensions(&self) -> &[String] {
            &self.extensions
        }
    }

    /// Mock registry implementation
    struct MockRegistry {
        factories: Vec<Box<dyn LspProviderFactory>>,
    }

    impl MockRegistry {
        fn new() -> Self {
            Self {
                factories: Vec::new(),
            }
        }
    }

    impl LspRegistry for MockRegistry {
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

    /// Mock LSP service
    struct MockLspService {
        workspace: PathBuf,
        available_extensions: Vec<String>,
    }

    impl MockLspService {
        fn new(workspace: PathBuf) -> Self {
            Self {
                workspace,
                available_extensions: vec!["rs".to_string(), "py".to_string()],
            }
        }
    }

    #[async_trait]
    impl LspService for MockLspService {
        async fn open_document(
            &self,
            _path: &Path,
            _language_id: &str,
            _text: &str,
        ) -> Result<(), LspError> {
            Ok(())
        }

        async fn update_document(&self, _path: &Path, _text: &str) -> Result<(), LspError> {
            Ok(())
        }

        async fn close_document(&self, _path: &Path) -> Result<(), LspError> {
            Ok(())
        }

        async fn completions(
            &self,
            _path: &Path,
            _position: Position,
        ) -> Result<Vec<CompletionItem>, LspError> {
            Ok(vec![])
        }

        async fn hover(&self, _path: &Path, _position: Position) -> Result<Option<Hover>, LspError> {
            Ok(None)
        }

        async fn goto_definition(
            &self,
            _path: &Path,
            _position: Position,
        ) -> Result<Vec<Location>, LspError> {
            Ok(vec![])
        }

        async fn find_references(
            &self,
            _path: &Path,
            _position: Position,
        ) -> Result<Vec<Location>, LspError> {
            Ok(vec![])
        }

        async fn document_symbols(&self, _path: &Path) -> Result<Vec<DocumentSymbol>, LspError> {
            Ok(vec![])
        }

        async fn format(&self, _path: &Path) -> Result<Vec<TextEdit>, LspError> {
            Ok(vec![])
        }

        async fn diagnostics(&self, _path: &Path) -> Vec<Diagnostic> {
            vec![]
        }

        fn is_available(&self, path: &Path) -> bool {
            path.extension()
                .and_then(|e| e.to_str())
                .map(|ext| self.available_extensions.iter().any(|e| e == ext))
                .unwrap_or(false)
        }

        async fn active_servers(&self) -> Vec<String> {
            vec!["mock-server".to_string()]
        }

        async fn shutdown(&self) -> Result<(), LspError> {
            Ok(())
        }
    }

    // LspRegistry trait tests

    #[test]
    fn test_registry_register_and_providers() {
        let mut registry = MockRegistry::new();
        assert!(registry.providers().is_empty());

        registry.register(Box::new(MockProviderFactory {
            name: "rust-analyzer".to_string(),
            extensions: vec!["rs".to_string()],
        }));

        assert_eq!(registry.providers().len(), 1);
        assert!(registry.providers().contains(&"rust-analyzer".to_string()));
    }

    #[test]
    fn test_registry_has_provider() {
        let mut registry = MockRegistry::new();

        registry.register(Box::new(MockProviderFactory {
            name: "rust-analyzer".to_string(),
            extensions: vec!["rs".to_string()],
        }));

        assert!(registry.has_provider("rs"));
        assert!(!registry.has_provider("py"));
    }

    #[test]
    fn test_registry_get_provider() {
        let mut registry = MockRegistry::new();

        registry.register(Box::new(MockProviderFactory {
            name: "rust-analyzer".to_string(),
            extensions: vec!["rs".to_string()],
        }));

        let provider = registry.get_provider(Path::new("main.rs"));
        assert!(provider.is_some());
        assert_eq!(provider.unwrap().name(), "rust-analyzer");

        let provider = registry.get_provider(Path::new("main.py"));
        assert!(provider.is_none());
    }

    #[test]
    fn test_registry_multiple_providers() {
        let mut registry = MockRegistry::new();

        registry.register(Box::new(MockProviderFactory {
            name: "rust-analyzer".to_string(),
            extensions: vec!["rs".to_string()],
        }));

        registry.register(Box::new(MockProviderFactory {
            name: "pyright".to_string(),
            extensions: vec!["py".to_string(), "pyi".to_string()],
        }));

        assert_eq!(registry.providers().len(), 2);
        assert!(registry.has_provider("rs"));
        assert!(registry.has_provider("py"));
        assert!(registry.has_provider("pyi"));
    }

    #[test]
    fn test_registry_no_extension() {
        let registry = MockRegistry::new();
        let provider = registry.get_provider(Path::new("Makefile"));
        assert!(provider.is_none());
    }

    // LspService trait tests

    #[test]
    fn test_service_is_available() {
        let service = MockLspService::new(PathBuf::from("/workspace"));

        assert!(service.is_available(Path::new("main.rs")));
        assert!(service.is_available(Path::new("script.py")));
        assert!(!service.is_available(Path::new("style.css")));
        assert!(!service.is_available(Path::new("Makefile")));
    }

    #[tokio::test]
    async fn test_service_open_document() {
        let service = MockLspService::new(PathBuf::from("/workspace"));
        let result = service
            .open_document(Path::new("main.rs"), "rust", "fn main() {}")
            .await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_service_update_document() {
        let service = MockLspService::new(PathBuf::from("/workspace"));
        let result = service
            .update_document(Path::new("main.rs"), "fn main() { println!(); }")
            .await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_service_close_document() {
        let service = MockLspService::new(PathBuf::from("/workspace"));
        let result = service.close_document(Path::new("main.rs")).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_service_completions() {
        let service = MockLspService::new(PathBuf::from("/workspace"));
        let result = service
            .completions(Path::new("main.rs"), Position::new(0, 0))
            .await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_service_hover() {
        let service = MockLspService::new(PathBuf::from("/workspace"));
        let result = service.hover(Path::new("main.rs"), Position::new(0, 0)).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_service_goto_definition() {
        let service = MockLspService::new(PathBuf::from("/workspace"));
        let result = service
            .goto_definition(Path::new("main.rs"), Position::new(0, 0))
            .await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_service_find_references() {
        let service = MockLspService::new(PathBuf::from("/workspace"));
        let result = service
            .find_references(Path::new("main.rs"), Position::new(0, 0))
            .await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_service_document_symbols() {
        let service = MockLspService::new(PathBuf::from("/workspace"));
        let result = service.document_symbols(Path::new("main.rs")).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_service_format() {
        let service = MockLspService::new(PathBuf::from("/workspace"));
        let result = service.format(Path::new("main.rs")).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_service_diagnostics() {
        let service = MockLspService::new(PathBuf::from("/workspace"));
        let diags = service.diagnostics(Path::new("main.rs")).await;
        assert!(diags.is_empty());
    }

    #[tokio::test]
    async fn test_service_active_servers() {
        let service = MockLspService::new(PathBuf::from("/workspace"));
        let servers = service.active_servers().await;
        assert_eq!(servers.len(), 1);
        assert!(servers.contains(&"mock-server".to_string()));
    }

    #[tokio::test]
    async fn test_service_shutdown() {
        let service = MockLspService::new(PathBuf::from("/workspace"));
        let result = service.shutdown().await;
        assert!(result.is_ok());
    }

    // LspProviderFactory trait tests

    #[test]
    fn test_provider_factory_create() {
        let factory = MockProviderFactory {
            name: "test-provider".to_string(),
            extensions: vec!["test".to_string()],
        };

        let provider = factory.create();
        assert_eq!(provider.name(), "test-provider");
    }

    #[test]
    fn test_provider_factory_name() {
        let factory = MockProviderFactory {
            name: "my-provider".to_string(),
            extensions: vec![],
        };
        assert_eq!(factory.name(), "my-provider");
    }

    #[test]
    fn test_provider_factory_extensions() {
        let factory = MockProviderFactory {
            name: "test".to_string(),
            extensions: vec!["rs".to_string(), "rlib".to_string()],
        };
        assert_eq!(factory.extensions().len(), 2);
        assert!(factory.extensions().contains(&"rs".to_string()));
        assert!(factory.extensions().contains(&"rlib".to_string()));
    }
}
