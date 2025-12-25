//! Error types for GQL

use crate::Span;
use thiserror::Error;

/// Main error type for GQL operations
#[derive(Error, Debug, Clone, PartialEq)]
pub enum GqlError {
    // Parse errors
    #[error("Parse error at position {}: {}", span.start, message)]
    Parse { message: String, span: Span },

    #[error("Unexpected token: expected {expected}, found {found}")]
    UnexpectedToken {
        expected: String,
        found: String,
        span: Span,
    },

    #[error("Unexpected end of input")]
    UnexpectedEof,

    #[error("Invalid syntax: {0}")]
    InvalidSyntax(String),

    // Semantic errors
    #[error("Unknown table: {0}")]
    UnknownTable(String),

    #[error("Unknown column '{column}' for table '{table}'")]
    UnknownColumn { column: String, table: String },

    #[error("Type mismatch: expected {expected}, found {found}")]
    TypeMismatch { expected: String, found: String },

    #[error("Invalid value for column '{column}': {reason}")]
    InvalidValue { column: String, reason: String },

    // Git errors
    #[error("Repository not found: {0}")]
    RepositoryNotFound(String),

    #[error("Not a git repository: {0}")]
    NotARepository(String),

    #[error("Git operation failed: {0}")]
    GitOperation(String),

    #[error("Invalid commit reference: {0}")]
    InvalidCommitRef(String),

    #[error("Branch not found: {0}")]
    BranchNotFound(String),

    #[error("Tag not found: {0}")]
    TagNotFound(String),

    #[error("File not found: {0}")]
    FileNotFound(String),

    #[error("Merge conflict in file: {0}")]
    MergeConflict(String),

    // Execution errors
    #[error("Execution error: {0}")]
    Execution(String),

    #[error("Operation not supported via git2, requires CLI: {0}")]
    RequiresCli(String),

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("Operation timeout after {0}ms")]
    Timeout(u64),

    #[error("Operation cancelled")]
    Cancelled,

    // IO errors
    #[error("IO error: {0}")]
    Io(String),
}

impl GqlError {
    /// Create a parse error
    pub fn parse(message: impl Into<String>, span: Span) -> Self {
        Self::Parse {
            message: message.into(),
            span,
        }
    }

    /// Create an unexpected token error
    pub fn unexpected_token(
        expected: impl Into<String>,
        found: impl Into<String>,
        span: Span,
    ) -> Self {
        Self::UnexpectedToken {
            expected: expected.into(),
            found: found.into(),
            span,
        }
    }

    /// Create a git operation error
    pub fn git(message: impl Into<String>) -> Self {
        Self::GitOperation(message.into())
    }

    /// Create an execution error
    pub fn execution(message: impl Into<String>) -> Self {
        Self::Execution(message.into())
    }
}

/// Result type alias for GQL operations
pub type Result<T> = std::result::Result<T, GqlError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_error() {
        let err = GqlError::parse("unexpected character", Span::new(10, 11));
        assert!(err.to_string().contains("position 10"));
    }

    #[test]
    fn test_unexpected_token_error() {
        let err = GqlError::unexpected_token("SELECT", "INSERT", Span::new(0, 6));
        assert!(err.to_string().contains("SELECT"));
        assert!(err.to_string().contains("INSERT"));
    }

    #[test]
    fn test_unknown_table_error() {
        let err = GqlError::UnknownTable("foo".to_string());
        assert!(err.to_string().contains("foo"));
    }
}
