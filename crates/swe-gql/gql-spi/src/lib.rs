//! GQL SPI - Service Provider Interface for Git backends
//!
//! This crate defines the traits that backend implementations must satisfy:
//! - `GitBackend` - For git2-based operations
//! - `GitCliBackend` - For CLI fallback operations

mod backend;
mod cli;
mod filter;

pub use backend::*;
pub use cli::*;
pub use filter::*;
