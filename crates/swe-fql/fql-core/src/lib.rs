//! FQL Core - Implementation Layer (L4)
//!
//! This crate provides the core implementation of the File Query Language (FQL).
//! It implements the lexer, parser, optimizer, and executor that coordinate
//! backend services to execute queries.

pub mod lexer;
pub mod parser;
pub mod optimizer;
pub mod executor;
pub mod backends;

// Re-export key types
pub use lexer::Lexer;
pub use parser::Parser;
pub use optimizer::Optimizer;
pub use executor::{Executor, ExecutorConfig};
