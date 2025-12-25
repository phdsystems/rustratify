//! GQL Core - Implementation of Git Query Language
//!
//! This crate contains the core implementation:
//! - Lexer for tokenization
//! - Parser for AST construction
//! - Optimizer for query optimization
//! - Executor for query execution
//! - Backends for git2 and CLI

mod lexer;
mod parser;
mod optimizer;
mod executor;
pub mod backends;

pub use lexer::Lexer;
pub use parser::Parser;
pub use optimizer::Optimizer;
pub use executor::GqlEngine;
