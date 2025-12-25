//! ql-core: Lexer, Parser, Optimizer, Executor
//!
//! This crate contains the core query processing pipeline.

mod token;
mod ast;
mod lexer;
mod parser;
mod optimizer;
pub mod schema;

pub use token::{Token, TokenKind, Span};
pub use ast::*;
pub use lexer::Lexer;
pub use parser::Parser;
pub use optimizer::Optimizer;
pub use schema::{SchemaRegistry, DomainSchema, TableSchema, ColumnSchema, OperationSchema, ParameterSchema, ResolvedTable};

// Re-export from dependencies
pub use ql_api::{QlError, Result, QueryEngine, QueryOptions, QueryResult};
pub use ql_spi::{GitBackend, GitCliBackend, FileBackend, DockerBackend};
