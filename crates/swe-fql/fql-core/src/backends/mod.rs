//! Backend implementations for FQL
//!
//! This module provides concrete implementations of the SPI traits:
//! - `ripgrep` - Content search using ripgrep crates
//! - `glob` - Path matching using glob patterns
//! - `fs` - Filesystem metadata operations
//! - `lsp` - Language Server Protocol integration (stub)
//! - `treesitter` - Tree-sitter AST parsing (stub)

pub mod fs;
pub mod glob;
pub mod lsp;
pub mod ripgrep;
pub mod treesitter;

// Re-export main types for convenience
pub use fs::{parse_size_string, parse_time_string, FsMetadataProvider};
pub use glob::GlobMatcher;
pub use ripgrep::RipgrepSearcher;
