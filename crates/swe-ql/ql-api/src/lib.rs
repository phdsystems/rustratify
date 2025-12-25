//! ql-api: Query engine traits and shared types
//!
//! This crate defines the consumer-facing API for swe-ql.

mod engine;
mod error;
mod result;

pub use engine::{QueryEngine, QueryOptions};
pub use error::{QlError, Result};
pub use result::{QueryResult, QueryStats, Row, WriteResult};
