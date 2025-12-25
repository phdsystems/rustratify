//! Error types for swe-ql

use thiserror::Error;

/// Result type alias
pub type Result<T> = std::result::Result<T, QlError>;

/// Query language errors
#[derive(Debug, Error)]
pub enum QlError {
    #[error("Parse error at {span}: {message}")]
    Parse { message: String, span: String },

    #[error("Unknown table: {0}")]
    UnknownTable(String),

    #[error("Unknown column: {0}")]
    UnknownColumn(String),

    #[error("Type error: {0}")]
    TypeError(String),

    #[error("Backend error: {0}")]
    Backend(String),

    #[error("Operation requires CLI: {0}")]
    RequiresCli(String),

    #[error("Not a repository: {0}")]
    NotARepository(String),

    #[error("Path not found: {0}")]
    PathNotFound(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("{0}")]
    Other(String),
}

impl QlError {
    pub fn parse(message: impl Into<String>, span: impl Into<String>) -> Self {
        Self::Parse {
            message: message.into(),
            span: span.into(),
        }
    }

    pub fn backend(message: impl Into<String>) -> Self {
        Self::Backend(message.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_error() {
        let err = QlError::parse("unexpected character", "10");
        assert!(err.to_string().contains("10"));
    }

    #[test]
    fn test_unknown_table_error() {
        let err = QlError::UnknownTable("foo".to_string());
        assert!(err.to_string().contains("foo"));
    }

    #[test]
    fn test_backend_error() {
        let err = QlError::backend("git operation failed");
        assert!(err.to_string().contains("git operation failed"));
    }

    // =========================================================================
    // Error Propagation Tests (Mutation Testing Pattern)
    // =========================================================================

    #[test]
    fn test_error_preserves_parse_message() {
        // MUTANT: Verify error message is not lost
        let err = QlError::parse("syntax error near SELECT", "5:10");
        let msg = err.to_string();
        assert!(msg.contains("syntax error"));
        assert!(msg.contains("5:10"));
    }

    #[test]
    fn test_error_preserves_unknown_column() {
        let err = QlError::UnknownColumn("foobar".to_string());
        assert!(err.to_string().contains("foobar"));
    }

    #[test]
    fn test_error_preserves_type_error() {
        let err = QlError::TypeError("expected string, got number".to_string());
        assert!(err.to_string().contains("expected string"));
    }

    #[test]
    fn test_error_preserves_requires_cli() {
        let err = QlError::RequiresCli("REBASE feature ON main".to_string());
        assert!(err.to_string().contains("REBASE"));
    }

    #[test]
    fn test_error_preserves_not_a_repository() {
        let err = QlError::NotARepository("/path/to/dir".to_string());
        assert!(err.to_string().contains("/path/to/dir"));
    }

    #[test]
    fn test_error_preserves_path_not_found() {
        let err = QlError::PathNotFound("/missing/path".to_string());
        assert!(err.to_string().contains("/missing/path"));
    }

    #[test]
    fn test_error_preserves_other() {
        let err = QlError::Other("custom error message".to_string());
        assert!(err.to_string().contains("custom error message"));
    }

    #[test]
    fn test_io_error_conversion() {
        // MUTANT: Verify IO error conversion preserves info
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let err: QlError = io_err.into();
        assert!(matches!(err, QlError::Io(_)));
    }

    #[test]
    fn test_all_error_variants_display() {
        // MUTANT: Ensure all variants implement Display correctly
        let errors: Vec<QlError> = vec![
            QlError::parse("msg", "span"),
            QlError::UnknownTable("t".to_string()),
            QlError::UnknownColumn("c".to_string()),
            QlError::TypeError("type".to_string()),
            QlError::backend("backend"),
            QlError::RequiresCli("cli".to_string()),
            QlError::NotARepository("repo".to_string()),
            QlError::PathNotFound("path".to_string()),
            QlError::Other("other".to_string()),
        ];

        for err in errors {
            // Ensure to_string() doesn't panic and returns non-empty
            let msg = err.to_string();
            assert!(!msg.is_empty());
        }
    }
}
