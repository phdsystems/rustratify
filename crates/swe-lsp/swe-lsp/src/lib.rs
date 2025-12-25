//! LSP - Language Server Protocol client for SWE Studio
//!
//! This crate provides code intelligence features through language servers:
//! - Autocomplete
//! - Go to definition
//! - Find references
//! - Hover information
//! - Diagnostics (errors/warnings)
//! - Code formatting
//!
//! # Architecture
//!
//! This module follows the SEA (Stratified Encapsulation Architecture) pattern:
//! - `lsp-common`: Shared types (Position, Range, Diagnostic, etc.)
//! - `lsp-spi`: Provider trait for language server implementations
//! - `lsp-api`: Public service interface
//! - `lsp-core`: JSON-RPC client and built-in providers
//!
//! # Quick Start
//!
//! ```ignore
//! use swe_lsp::{LspService, LspServiceImpl, Position};
//! use std::path::Path;
//!
//! #[tokio::main]
//! async fn main() {
//!     let service = LspServiceImpl::new("/workspace".into());
//!
//!     // Open a file
//!     let path = Path::new("src/main.rs");
//!     let text = std::fs::read_to_string(path).unwrap();
//!     service.open_document(path, "rust", &text).await.unwrap();
//!
//!     // Get completions
//!     let completions = service.completions(path, Position::new(10, 5)).await.unwrap();
//!
//!     // Cleanup
//!     service.shutdown().await.unwrap();
//! }
//! ```
//!
//! # Supported Languages
//!
//! Built-in support for:
//! - Rust (rust-analyzer)
//! - Python (pyright)
//! - TypeScript/JavaScript (typescript-language-server)
//! - C/C++ (clangd)
//! - Go (gopls)

// Re-export common types
pub use lsp_common::{
    CompletionItem, CompletionItemKind, Diagnostic, DiagnosticSeverity, DocumentSymbol, Hover,
    Location, LspError, Position, Range, ServerCapabilities, ServerConfig, SymbolKind, TextEdit,
};

// Re-export SPI traits
pub use lsp_spi::{LspProvider, LspProviderFactory};

// Re-export API traits
pub use lsp_api::{LspRegistry, LspService, LspServiceBuilder};

// Re-export core implementations
pub use lsp_core::{GenericProvider, JsonRpcClient, LspServiceImpl, ProviderRegistry, BUILTIN_SERVERS};

/// Create a new LSP service with default configuration
pub fn create_service(workspace_root: std::path::PathBuf) -> LspServiceImpl {
    LspServiceImpl::new(workspace_root)
}

/// Create a new LSP service with a custom registry
pub fn create_service_with_registry(
    workspace_root: std::path::PathBuf,
    registry: ProviderRegistry,
) -> LspServiceImpl {
    LspServiceImpl::with_registry(workspace_root, registry)
}
