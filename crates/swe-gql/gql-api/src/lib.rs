//! GQL API - Consumer-facing traits for Git Query Language
//!
//! This crate defines the public API that consumers use:
//! - `QueryEngine` - Main query execution interface
//! - `ResultStream` - Streaming results for large queries
//!
//! Following the SEA pattern, this API layer re-exports core types from gql-spi
//! for consumer convenience.

mod engine;
mod stream;

pub use engine::*;
pub use stream::*;

// Re-export core types from gql-spi for consumer convenience
pub use gql_spi::{
    // Error types
    GqlError, Result, Span,
    // Model types
    Row, CommitRow, BranchRow, TagRow, DiffRow, BlameRow, StatusRow, RemoteRow, StashRow, FileRow,
    DiffStatus, DiffHunk, DiffLine, DiffLineOrigin, FileStatus,
    QueryResult, QueryStats, ExecutionPlan, PlanStep, WriteResult,
    // AST types
    Statement, SelectStatement, InsertStatement, UpdateStatement, DeleteStatement,
    Column, Table, OrderBy, OrderByColumn, OrderDirection, Assignment,
    RebaseStatement, StashStatement, CherryPickStatement, MergeStatement, CheckoutStatement,
    PushStatement, PullStatement, FetchStatement, StashOperation, CheckoutTarget,
    Expression, BinaryExpr, UnaryExpr, ComparisonExpr, BetweenExpr, InExpr, LikeExpr, IsNullExpr,
    BinaryOperator, UnaryOperator, ComparisonOperator, Value,
    // Token types
    Token, TokenKind,
};
