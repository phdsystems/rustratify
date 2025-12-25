//! LSP SPI - Service Provider Interface for language server implementations

use async_trait::async_trait;
use lsp_common::{
    CompletionItem, Diagnostic, DocumentSymbol, Hover, Location, LspError, Position,
    ServerCapabilities, TextEdit,
};
use std::path::Path;

/// Language server provider trait
///
/// Implement this trait to add support for a new language server.
/// Each provider handles communication with a specific language server
/// (e.g., rust-analyzer, pyright, gopls).
#[async_trait]
pub trait LspProvider: Send + Sync {
    /// Get the provider name (e.g., "rust-analyzer")
    fn name(&self) -> &str;

    /// Get supported file extensions (e.g., ["rs"])
    fn extensions(&self) -> &[String];

    /// Check if this provider supports the given file
    fn supports_file(&self, path: &Path) -> bool {
        path.extension()
            .and_then(|e| e.to_str())
            .map(|ext| self.extensions().iter().any(|e| e == ext))
            .unwrap_or(false)
    }

    /// Start the language server
    async fn start(&mut self) -> Result<(), LspError>;

    /// Initialize the server for a workspace
    async fn initialize(&mut self, workspace_root: &Path) -> Result<ServerCapabilities, LspError>;

    /// Shutdown the server
    async fn shutdown(&mut self) -> Result<(), LspError>;

    /// Check if the server is running
    fn is_running(&self) -> bool;

    /// Notify that a document was opened
    async fn did_open(
        &mut self,
        uri: &str,
        language_id: &str,
        version: i32,
        text: &str,
    ) -> Result<(), LspError>;

    /// Notify that a document changed
    async fn did_change(&mut self, uri: &str, version: i32, text: &str) -> Result<(), LspError>;

    /// Notify that a document was closed
    async fn did_close(&mut self, uri: &str) -> Result<(), LspError>;

    /// Request completions at a position
    async fn completion(
        &mut self,
        uri: &str,
        position: Position,
    ) -> Result<Vec<CompletionItem>, LspError>;

    /// Request hover information
    async fn hover(&mut self, uri: &str, position: Position) -> Result<Option<Hover>, LspError>;

    /// Go to definition
    async fn goto_definition(
        &mut self,
        uri: &str,
        position: Position,
    ) -> Result<Vec<Location>, LspError>;

    /// Find references
    async fn find_references(
        &mut self,
        uri: &str,
        position: Position,
    ) -> Result<Vec<Location>, LspError>;

    /// Get document symbols
    async fn document_symbols(&mut self, uri: &str) -> Result<Vec<DocumentSymbol>, LspError>;

    /// Format document
    async fn format(&mut self, uri: &str) -> Result<Vec<TextEdit>, LspError>;

    /// Get diagnostics for a document
    async fn get_diagnostics(&self, uri: &str) -> Vec<Diagnostic>;
}

/// Factory for creating LSP providers
pub trait LspProviderFactory: Send + Sync {
    /// Create a new provider instance
    fn create(&self) -> Box<dyn LspProvider>;

    /// Get the provider name
    fn name(&self) -> &str;

    /// Get supported extensions
    fn extensions(&self) -> &[String];
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mock provider for testing
    struct MockProvider {
        name: String,
        extensions: Vec<String>,
        running: bool,
        diagnostics: Vec<Diagnostic>,
    }

    impl MockProvider {
        fn new(name: &str, extensions: Vec<&str>) -> Self {
            Self {
                name: name.to_string(),
                extensions: extensions.into_iter().map(String::from).collect(),
                running: false,
                diagnostics: Vec::new(),
            }
        }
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
            self.running = true;
            Ok(())
        }

        async fn initialize(&mut self, _workspace_root: &Path) -> Result<ServerCapabilities, LspError> {
            Ok(ServerCapabilities::all())
        }

        async fn shutdown(&mut self) -> Result<(), LspError> {
            self.running = false;
            Ok(())
        }

        fn is_running(&self) -> bool {
            self.running
        }

        async fn did_open(&mut self, _uri: &str, _lang: &str, _ver: i32, _text: &str) -> Result<(), LspError> {
            Ok(())
        }

        async fn did_change(&mut self, _uri: &str, _ver: i32, _text: &str) -> Result<(), LspError> {
            Ok(())
        }

        async fn did_close(&mut self, _uri: &str) -> Result<(), LspError> {
            Ok(())
        }

        async fn completion(&mut self, _uri: &str, _pos: Position) -> Result<Vec<CompletionItem>, LspError> {
            Ok(vec![CompletionItem {
                label: "test_completion".to_string(),
                kind: None,
                detail: None,
                documentation: None,
                insert_text: None,
                sort_text: None,
            }])
        }

        async fn hover(&mut self, _uri: &str, _pos: Position) -> Result<Option<Hover>, LspError> {
            Ok(Some(Hover {
                contents: "Mock hover".to_string(),
                range: None,
            }))
        }

        async fn goto_definition(&mut self, _uri: &str, _pos: Position) -> Result<Vec<Location>, LspError> {
            Ok(vec![])
        }

        async fn find_references(&mut self, _uri: &str, _pos: Position) -> Result<Vec<Location>, LspError> {
            Ok(vec![])
        }

        async fn document_symbols(&mut self, _uri: &str) -> Result<Vec<DocumentSymbol>, LspError> {
            Ok(vec![])
        }

        async fn format(&mut self, _uri: &str) -> Result<Vec<TextEdit>, LspError> {
            Ok(vec![])
        }

        async fn get_diagnostics(&self, _uri: &str) -> Vec<Diagnostic> {
            self.diagnostics.clone()
        }
    }

    #[test]
    fn test_provider_name() {
        let provider = MockProvider::new("test-provider", vec!["rs"]);
        assert_eq!(provider.name(), "test-provider");
    }

    #[test]
    fn test_provider_extensions() {
        let provider = MockProvider::new("test", vec!["rs", "py"]);
        assert_eq!(provider.extensions().len(), 2);
        assert!(provider.extensions().contains(&"rs".to_string()));
    }

    #[test]
    fn test_supports_file() {
        let provider = MockProvider::new("rust", vec!["rs"]);
        assert!(provider.supports_file(Path::new("main.rs")));
        assert!(!provider.supports_file(Path::new("main.py")));
        assert!(!provider.supports_file(Path::new("noext")));
    }

    #[test]
    fn test_supports_file_multiple_extensions() {
        let provider = MockProvider::new("typescript", vec!["ts", "tsx", "js", "jsx"]);
        assert!(provider.supports_file(Path::new("app.ts")));
        assert!(provider.supports_file(Path::new("component.tsx")));
        assert!(provider.supports_file(Path::new("script.js")));
        assert!(!provider.supports_file(Path::new("style.css")));
    }

    #[tokio::test]
    async fn test_provider_lifecycle() {
        let mut provider = MockProvider::new("test", vec!["rs"]);

        assert!(!provider.is_running());

        provider.start().await.unwrap();
        assert!(provider.is_running());

        provider.shutdown().await.unwrap();
        assert!(!provider.is_running());
    }

    #[tokio::test]
    async fn test_provider_initialize() {
        let mut provider = MockProvider::new("test", vec!["rs"]);
        provider.start().await.unwrap();

        let caps = provider.initialize(Path::new("/workspace")).await.unwrap();
        assert!(caps.completion);
        assert!(caps.hover);
    }

    #[tokio::test]
    async fn test_provider_completion() {
        let mut provider = MockProvider::new("test", vec!["rs"]);
        provider.start().await.unwrap();

        let items = provider
            .completion("file:///test.rs", Position::new(0, 0))
            .await
            .unwrap();

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].label, "test_completion");
    }

    #[tokio::test]
    async fn test_provider_hover() {
        let mut provider = MockProvider::new("test", vec!["rs"]);
        provider.start().await.unwrap();

        let hover = provider
            .hover("file:///test.rs", Position::new(0, 0))
            .await
            .unwrap();

        assert!(hover.is_some());
        assert_eq!(hover.unwrap().contents, "Mock hover");
    }

    #[tokio::test]
    async fn test_provider_document_operations() {
        let mut provider = MockProvider::new("test", vec!["rs"]);
        provider.start().await.unwrap();

        // Open
        provider
            .did_open("file:///test.rs", "rust", 1, "fn main() {}")
            .await
            .unwrap();

        // Change
        provider
            .did_change("file:///test.rs", 2, "fn main() { println!(); }")
            .await
            .unwrap();

        // Close
        provider.did_close("file:///test.rs").await.unwrap();
    }
}
