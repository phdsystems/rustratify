//! LSP service implementation

use crate::registry::ProviderRegistry;
use async_trait::async_trait;
use lsp_api::{LspRegistry, LspService};
use lsp_common::{
    CompletionItem, Diagnostic, DocumentSymbol, Hover, Location, LspError, Position, TextEdit,
};
use lsp_spi::LspProvider;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::RwLock;

/// LSP service implementation
pub struct LspServiceImpl {
    workspace_root: PathBuf,
    registry: ProviderRegistry,
    providers: Arc<RwLock<HashMap<String, Box<dyn LspProvider>>>>,
    document_languages: Arc<RwLock<HashMap<String, String>>>,
}

impl LspServiceImpl {
    pub fn new(workspace_root: PathBuf) -> Self {
        Self {
            workspace_root,
            registry: ProviderRegistry::with_defaults(),
            providers: Arc::new(RwLock::new(HashMap::new())),
            document_languages: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn with_registry(workspace_root: PathBuf, registry: ProviderRegistry) -> Self {
        Self {
            workspace_root,
            registry,
            providers: Arc::new(RwLock::new(HashMap::new())),
            document_languages: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    fn file_to_uri(path: &Path) -> String {
        format!("file://{}", path.display())
    }

    #[cfg(test)]
    fn extension_to_language(ext: &str) -> &str {
        match ext {
            "rs" => "rust",
            "py" | "pyi" => "python",
            "ts" => "typescript",
            "tsx" => "typescriptreact",
            "js" => "javascript",
            "jsx" => "javascriptreact",
            "c" | "h" => "c",
            "cpp" | "cc" | "cxx" | "hpp" => "cpp",
            "go" => "go",
            _ => ext,
        }
    }

    async fn ensure_provider(&self, path: &Path) -> Result<Option<String>, LspError> {
        let ext = match path.extension().and_then(|e| e.to_str()) {
            Some(e) => e,
            None => return Ok(None),
        };

        // Check if we already have a provider for this extension
        {
            let providers = self.providers.read().await;
            if providers.contains_key(ext) {
                return Ok(Some(ext.to_string()));
            }
        }

        // Try to create a new provider
        let mut provider = match self.registry.get_provider(path) {
            Some(p) => p,
            None => return Ok(None),
        };

        // Start and initialize the provider
        if let Err(e) = provider.start().await {
            tracing::warn!("Failed to start LSP provider: {}", e);
            return Ok(None);
        }

        // Find workspace root for this file
        let workspace = self.find_workspace_root(path);

        if let Err(e) = provider.initialize(&workspace).await {
            tracing::warn!("Failed to initialize LSP provider: {}", e);
            return Ok(None);
        }

        // Store the provider
        {
            let mut providers = self.providers.write().await;
            providers.insert(ext.to_string(), provider);
        }

        Ok(Some(ext.to_string()))
    }

    fn find_workspace_root(&self, _file_path: &Path) -> PathBuf {
        // TODO: Search for project root patterns
        self.workspace_root.clone()
    }
}

#[async_trait]
impl LspService for LspServiceImpl {
    async fn open_document(
        &self,
        path: &Path,
        language_id: &str,
        text: &str,
    ) -> Result<(), LspError> {
        let ext = match self.ensure_provider(path).await? {
            Some(e) => e,
            None => return Ok(()),
        };

        let uri = Self::file_to_uri(path);

        // Store language mapping
        {
            let mut langs = self.document_languages.write().await;
            langs.insert(uri.clone(), language_id.to_string());
        }

        let mut providers = self.providers.write().await;
        if let Some(provider) = providers.get_mut(&ext) {
            provider.did_open(&uri, language_id, 1, text).await?;
        }

        Ok(())
    }

    async fn update_document(&self, path: &Path, text: &str) -> Result<(), LspError> {
        let ext = match path.extension().and_then(|e| e.to_str()) {
            Some(e) => e,
            None => return Ok(()),
        };

        let uri = Self::file_to_uri(path);

        let mut providers = self.providers.write().await;
        if let Some(provider) = providers.get_mut(ext) {
            provider.did_change(&uri, 2, text).await?;
        }

        Ok(())
    }

    async fn close_document(&self, path: &Path) -> Result<(), LspError> {
        let ext = match path.extension().and_then(|e| e.to_str()) {
            Some(e) => e,
            None => return Ok(()),
        };

        let uri = Self::file_to_uri(path);

        // Remove language mapping
        {
            let mut langs = self.document_languages.write().await;
            langs.remove(&uri);
        }

        let mut providers = self.providers.write().await;
        if let Some(provider) = providers.get_mut(ext) {
            provider.did_close(&uri).await?;
        }

        Ok(())
    }

    async fn completions(
        &self,
        path: &Path,
        position: Position,
    ) -> Result<Vec<CompletionItem>, LspError> {
        let ext = match self.ensure_provider(path).await? {
            Some(e) => e,
            None => return Ok(Vec::new()),
        };

        let uri = Self::file_to_uri(path);

        let mut providers = self.providers.write().await;
        if let Some(provider) = providers.get_mut(&ext) {
            return provider.completion(&uri, position).await;
        }

        Ok(Vec::new())
    }

    async fn hover(&self, path: &Path, position: Position) -> Result<Option<Hover>, LspError> {
        let ext = match self.ensure_provider(path).await? {
            Some(e) => e,
            None => return Ok(None),
        };

        let uri = Self::file_to_uri(path);

        let mut providers = self.providers.write().await;
        if let Some(provider) = providers.get_mut(&ext) {
            return provider.hover(&uri, position).await;
        }

        Ok(None)
    }

    async fn goto_definition(
        &self,
        path: &Path,
        position: Position,
    ) -> Result<Vec<Location>, LspError> {
        let ext = match self.ensure_provider(path).await? {
            Some(e) => e,
            None => return Ok(Vec::new()),
        };

        let uri = Self::file_to_uri(path);

        let mut providers = self.providers.write().await;
        if let Some(provider) = providers.get_mut(&ext) {
            return provider.goto_definition(&uri, position).await;
        }

        Ok(Vec::new())
    }

    async fn find_references(
        &self,
        path: &Path,
        position: Position,
    ) -> Result<Vec<Location>, LspError> {
        let ext = match self.ensure_provider(path).await? {
            Some(e) => e,
            None => return Ok(Vec::new()),
        };

        let uri = Self::file_to_uri(path);

        let mut providers = self.providers.write().await;
        if let Some(provider) = providers.get_mut(&ext) {
            return provider.find_references(&uri, position).await;
        }

        Ok(Vec::new())
    }

    async fn document_symbols(&self, path: &Path) -> Result<Vec<DocumentSymbol>, LspError> {
        let ext = match self.ensure_provider(path).await? {
            Some(e) => e,
            None => return Ok(Vec::new()),
        };

        let uri = Self::file_to_uri(path);

        let mut providers = self.providers.write().await;
        if let Some(provider) = providers.get_mut(&ext) {
            return provider.document_symbols(&uri).await;
        }

        Ok(Vec::new())
    }

    async fn format(&self, path: &Path) -> Result<Vec<TextEdit>, LspError> {
        let ext = match self.ensure_provider(path).await? {
            Some(e) => e,
            None => return Ok(Vec::new()),
        };

        let uri = Self::file_to_uri(path);

        let mut providers = self.providers.write().await;
        if let Some(provider) = providers.get_mut(&ext) {
            return provider.format(&uri).await;
        }

        Ok(Vec::new())
    }

    async fn diagnostics(&self, path: &Path) -> Vec<Diagnostic> {
        let ext = match path.extension().and_then(|e| e.to_str()) {
            Some(e) => e,
            None => return Vec::new(),
        };

        let uri = Self::file_to_uri(path);

        let providers = self.providers.read().await;
        if let Some(provider) = providers.get(ext) {
            return provider.get_diagnostics(&uri).await;
        }

        Vec::new()
    }

    fn is_available(&self, path: &Path) -> bool {
        path.extension()
            .and_then(|e| e.to_str())
            .map(|ext| self.registry.has_provider(ext))
            .unwrap_or(false)
    }

    async fn active_servers(&self) -> Vec<String> {
        let providers = self.providers.read().await;
        providers
            .values()
            .map(|p| p.name().to_string())
            .collect()
    }

    async fn shutdown(&self) -> Result<(), LspError> {
        let mut providers = self.providers.write().await;
        for (_, mut provider) in providers.drain() {
            let _ = provider.shutdown().await;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_service_creation() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        assert!(service.is_available(Path::new("test.rs")));
        assert!(!service.is_available(Path::new("test.xyz")));
    }

    #[test]
    fn test_service_with_registry() {
        let temp = TempDir::new().unwrap();
        let registry = ProviderRegistry::new();
        let service = LspServiceImpl::with_registry(temp.path().to_path_buf(), registry);
        // Empty registry should not have providers for any extension
        assert!(!service.is_available(Path::new("test.rs")));
    }

    #[test]
    fn test_service_with_custom_registry() {
        let temp = TempDir::new().unwrap();
        let mut registry = ProviderRegistry::new();
        registry.register_config(
            lsp_common::ServerConfig::new("custom", "cmd").with_extensions(vec!["custom"]),
        );
        let service = LspServiceImpl::with_registry(temp.path().to_path_buf(), registry);
        assert!(service.is_available(Path::new("file.custom")));
        assert!(!service.is_available(Path::new("test.rs")));
    }

    #[test]
    fn test_is_available_rust() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        assert!(service.is_available(Path::new("main.rs")));
        assert!(service.is_available(Path::new("lib.rs")));
        assert!(service.is_available(Path::new("mod.rs")));
    }

    #[test]
    fn test_is_available_python() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        assert!(service.is_available(Path::new("script.py")));
        assert!(service.is_available(Path::new("types.pyi")));
    }

    #[test]
    fn test_is_available_typescript() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        assert!(service.is_available(Path::new("app.ts")));
        assert!(service.is_available(Path::new("component.tsx")));
        assert!(service.is_available(Path::new("script.js")));
        assert!(service.is_available(Path::new("component.jsx")));
    }

    #[test]
    fn test_is_available_c_cpp() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        assert!(service.is_available(Path::new("main.c")));
        assert!(service.is_available(Path::new("main.cpp")));
        assert!(service.is_available(Path::new("header.h")));
        assert!(service.is_available(Path::new("header.hpp")));
    }

    #[test]
    fn test_is_available_go() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        assert!(service.is_available(Path::new("main.go")));
    }

    #[test]
    fn test_is_available_unsupported() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        assert!(!service.is_available(Path::new("style.css")));
        assert!(!service.is_available(Path::new("index.html")));
        assert!(!service.is_available(Path::new("data.json")));
        assert!(!service.is_available(Path::new("config.yaml")));
    }

    #[test]
    fn test_is_available_no_extension() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        assert!(!service.is_available(Path::new("Makefile")));
        assert!(!service.is_available(Path::new("Dockerfile")));
        assert!(!service.is_available(Path::new("README")));
    }

    #[test]
    fn test_file_to_uri() {
        let uri = LspServiceImpl::file_to_uri(Path::new("/home/user/project/main.rs"));
        assert_eq!(uri, "file:///home/user/project/main.rs");
    }

    #[test]
    fn test_file_to_uri_relative() {
        let uri = LspServiceImpl::file_to_uri(Path::new("src/lib.rs"));
        assert!(uri.starts_with("file://"));
        assert!(uri.ends_with("src/lib.rs"));
    }

    #[test]
    fn test_extension_to_language_rust() {
        assert_eq!(LspServiceImpl::extension_to_language("rs"), "rust");
    }

    #[test]
    fn test_extension_to_language_python() {
        assert_eq!(LspServiceImpl::extension_to_language("py"), "python");
        assert_eq!(LspServiceImpl::extension_to_language("pyi"), "python");
    }

    #[test]
    fn test_extension_to_language_typescript() {
        assert_eq!(LspServiceImpl::extension_to_language("ts"), "typescript");
        assert_eq!(LspServiceImpl::extension_to_language("tsx"), "typescriptreact");
    }

    #[test]
    fn test_extension_to_language_javascript() {
        assert_eq!(LspServiceImpl::extension_to_language("js"), "javascript");
        assert_eq!(LspServiceImpl::extension_to_language("jsx"), "javascriptreact");
    }

    #[test]
    fn test_extension_to_language_c() {
        assert_eq!(LspServiceImpl::extension_to_language("c"), "c");
        assert_eq!(LspServiceImpl::extension_to_language("h"), "c");
    }

    #[test]
    fn test_extension_to_language_cpp() {
        assert_eq!(LspServiceImpl::extension_to_language("cpp"), "cpp");
        assert_eq!(LspServiceImpl::extension_to_language("cc"), "cpp");
        assert_eq!(LspServiceImpl::extension_to_language("cxx"), "cpp");
        assert_eq!(LspServiceImpl::extension_to_language("hpp"), "cpp");
    }

    #[test]
    fn test_extension_to_language_go() {
        assert_eq!(LspServiceImpl::extension_to_language("go"), "go");
    }

    #[test]
    fn test_extension_to_language_unknown() {
        // Unknown extensions return the extension itself
        assert_eq!(LspServiceImpl::extension_to_language("unknown"), "unknown");
        assert_eq!(LspServiceImpl::extension_to_language("css"), "css");
    }

    #[tokio::test]
    async fn test_active_servers_initially_empty() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        let servers = service.active_servers().await;
        assert!(servers.is_empty());
    }

    #[tokio::test]
    async fn test_diagnostics_no_provider() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        // No provider started, should return empty
        let diags = service.diagnostics(Path::new("test.rs")).await;
        assert!(diags.is_empty());
    }

    #[tokio::test]
    async fn test_diagnostics_no_extension() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        let diags = service.diagnostics(Path::new("Makefile")).await;
        assert!(diags.is_empty());
    }

    #[tokio::test]
    async fn test_shutdown_empty() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        // Should succeed even with no active providers
        let result = service.shutdown().await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_completions_no_extension() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        let result = service.completions(Path::new("Makefile"), Position::new(0, 0)).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[tokio::test]
    async fn test_hover_no_extension() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        let result = service.hover(Path::new("Makefile"), Position::new(0, 0)).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[tokio::test]
    async fn test_goto_definition_no_extension() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        let result = service.goto_definition(Path::new("Makefile"), Position::new(0, 0)).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[tokio::test]
    async fn test_find_references_no_extension() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        let result = service.find_references(Path::new("Makefile"), Position::new(0, 0)).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[tokio::test]
    async fn test_document_symbols_no_extension() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        let result = service.document_symbols(Path::new("Makefile")).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[tokio::test]
    async fn test_format_no_extension() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        let result = service.format(Path::new("Makefile")).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[tokio::test]
    async fn test_update_document_no_extension() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        let result = service.update_document(Path::new("Makefile"), "content").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_close_document_no_extension() {
        let temp = TempDir::new().unwrap();
        let service = LspServiceImpl::new(temp.path().to_path_buf());
        let result = service.close_document(Path::new("Makefile")).await;
        assert!(result.is_ok());
    }
}
