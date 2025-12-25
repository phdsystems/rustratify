//! Backend implementations for GQL
//!
//! This module contains concrete implementations of the SPI traits:
//! - `Git2Backend` - Uses git2 crate for native operations
//! - `CliBackend` - Falls back to git CLI for complex operations

mod git2_backend;
mod cli_backend;

pub use git2_backend::Git2Backend;
pub use cli_backend::CliBackend;
