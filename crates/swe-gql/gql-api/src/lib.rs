//! GQL API - Consumer-facing traits for Git Query Language
//!
//! This crate defines the public API that consumers use:
//! - `QueryEngine` - Main query execution interface
//! - `ResultStream` - Streaming results for large queries

mod engine;
mod stream;

pub use engine::*;
pub use stream::*;
