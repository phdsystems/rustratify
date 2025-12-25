//! File backend traits

use async_trait::async_trait;
use ql_api::Result;
use std::path::Path;

/// File backend for file system operations
#[async_trait]
pub trait FileBackend: Send + Sync {
    /// Open a directory
    fn open(&mut self, path: &Path) -> Result<()>;

    /// Query files
    async fn query_files(
        &self,
        pattern: Option<&str>,
        limit: Option<usize>,
    ) -> Result<Vec<FileData>>;

    /// Query symbols (requires tree-sitter)
    async fn query_symbols(
        &self,
        name: Option<&str>,
        kind: Option<&str>,
    ) -> Result<Vec<SymbolData>>;

    /// Query references (requires tree-sitter)
    async fn query_references(&self, symbol: &str) -> Result<Vec<ReferenceData>>;

    /// Search content (requires ripgrep)
    async fn search_content(
        &self,
        pattern: &str,
        path_pattern: Option<&str>,
    ) -> Result<Vec<ContentMatch>>;
}

// Data types returned by backends

#[derive(Debug, Clone)]
pub struct FileData {
    pub path: String,
    pub name: String,
    pub ext: Option<String>,
    pub is_dir: bool,
    pub size: u64,
    pub modified: String,
}

#[derive(Debug, Clone)]
pub struct SymbolData {
    pub name: String,
    pub kind: String,
    pub path: String,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone)]
pub struct ReferenceData {
    pub symbol: String,
    pub path: String,
    pub line: usize,
    pub column: usize,
    pub context: String,
}

#[derive(Debug, Clone)]
pub struct ContentMatch {
    pub path: String,
    pub line: usize,
    pub content: String,
}
