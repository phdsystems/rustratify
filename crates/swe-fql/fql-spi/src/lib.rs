//! FQL SPI (Service Provider Interface) Layer
//!
//! This is the L2 layer in the SEA pattern, defining provider traits that abstract
//! over different implementation strategies for file querying capabilities.

// Core types and models
pub mod ast;
pub mod errors;
pub mod models;
pub mod token;

// Provider traits
pub mod ast_provider;
pub mod content;
pub mod metadata;
pub mod path;
pub mod symbol;

// Re-export core types
pub use ast::*;
pub use errors::*;
pub use models::*;
pub use token::*;

// Re-export all traits for convenient access
pub use ast_provider::AstProvider;
pub use content::{ContentMatch, ContentSearcher, SearchOptions};
pub use metadata::{FileMetadata, MetadataProvider};
pub use path::PathMatcher;
pub use symbol::{SymbolKind, SymbolLocation, SymbolSearcher};
