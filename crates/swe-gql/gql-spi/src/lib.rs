//! GQL SPI - Service Provider Interface for Git backends
//!
//! Following the SEA pattern, this crate defines:
//! - Core types (models, errors, AST, tokens) - the foundation types
//! - Provider traits (GitBackend, GitCliBackend) - the SPI contracts
//! - Filter types - query filtering contracts
//!
//! This eliminates the need for gql-common by consolidating all shared types
//! in the SPI layer where they belong.

mod models;
mod errors;
mod ast;
mod token;
mod backend;
mod cli;
mod filter;

// Re-export all types for convenience
pub use models::*;
pub use errors::*;
pub use ast::*;
pub use token::*;
pub use backend::*;
pub use cli::*;
pub use filter::*;
