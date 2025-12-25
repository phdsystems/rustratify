//! GQL Common - Shared types for Git Query Language
//!
//! This crate provides the foundation types used across all GQL layers:
//! - Token types for lexical analysis
//! - AST nodes for query representation
//! - Git data types (CommitRow, BranchRow, etc.)
//! - Error types
//! - Query results

mod token;
mod ast;
mod types;
mod error;
mod result;

pub use token::*;
pub use ast::*;
pub use types::*;
pub use error::*;
pub use result::*;
