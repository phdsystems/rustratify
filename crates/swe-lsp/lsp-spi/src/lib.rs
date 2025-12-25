//! LSP SPI - Service Provider Interface for language server implementations

pub mod errors;
pub mod models;
pub mod traits;

// Re-export all types for convenience
pub use errors::LspError;
pub use models::{
    CompletionItem, CompletionItemKind, Diagnostic, DiagnosticSeverity, DocumentSymbol, Hover,
    Location, Position, Range, ServerCapabilities, ServerConfig, SymbolKind, TextEdit,
};
pub use traits::{LspProvider, LspProviderFactory};

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use std::path::Path;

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
