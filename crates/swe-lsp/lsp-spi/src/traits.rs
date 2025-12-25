//! Provider traits for language server implementations

use crate::errors::LspError;
use crate::models::{
    CompletionItem, Diagnostic, DocumentSymbol, Hover, Location, Position,
    ServerCapabilities, TextEdit,
};
use async_trait::async_trait;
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
