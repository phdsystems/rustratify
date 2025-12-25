use serde::{Deserialize, Serialize};

use crate::token::Span;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FqlError {
    Parse(ParseError),
    Execution(ExecutionError),
    InvalidField(String),
    InvalidOperator(String),
    InvalidPattern(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExecutionError {
    pub message: String,
    pub source: Option<String>,
}

impl ParseError {
    pub fn new(message: String, span: Span) -> Self {
        Self { message, span }
    }
}

impl ExecutionError {
    pub fn new(message: String, source: Option<String>) -> Self {
        Self { message, source }
    }
}

impl std::fmt::Display for FqlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FqlError::Parse(e) => write!(
                f,
                "Parse error at {}:{}: {}",
                e.span.start, e.span.end, e.message
            ),
            FqlError::Execution(e) => {
                if let Some(source) = &e.source {
                    write!(f, "Execution error: {} (source: {})", e.message, source)
                } else {
                    write!(f, "Execution error: {}", e.message)
                }
            }
            FqlError::InvalidField(field) => write!(f, "Invalid field: {}", field),
            FqlError::InvalidOperator(op) => write!(f, "Invalid operator: {}", op),
            FqlError::InvalidPattern(pattern) => write!(f, "Invalid pattern: {}", pattern),
        }
    }
}

impl std::error::Error for FqlError {}

/// Result type alias for FQL operations
pub type Result<T> = std::result::Result<T, FqlError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_error_new() {
        let span = Span::new(10, 20);
        let err = ParseError::new("unexpected token".to_string(), span);

        assert_eq!(err.message, "unexpected token");
        assert_eq!(err.span.start, 10);
        assert_eq!(err.span.end, 20);
    }

    #[test]
    fn test_execution_error_new() {
        let err = ExecutionError::new(
            "file not found".to_string(),
            Some("fs".to_string()),
        );

        assert_eq!(err.message, "file not found");
        assert_eq!(err.source, Some("fs".to_string()));
    }

    #[test]
    fn test_execution_error_without_source() {
        let err = ExecutionError::new("generic error".to_string(), None);

        assert_eq!(err.message, "generic error");
        assert!(err.source.is_none());
    }

    #[test]
    fn test_fql_error_parse_display() {
        let span = Span::new(5, 10);
        let parse_err = ParseError::new("invalid syntax".to_string(), span);
        let err = FqlError::Parse(parse_err);

        let display = format!("{}", err);
        assert!(display.contains("Parse error"));
        assert!(display.contains("5:10"));
        assert!(display.contains("invalid syntax"));
    }

    #[test]
    fn test_fql_error_execution_display_with_source() {
        let exec_err = ExecutionError::new(
            "search failed".to_string(),
            Some("ripgrep".to_string()),
        );
        let err = FqlError::Execution(exec_err);

        let display = format!("{}", err);
        assert!(display.contains("Execution error"));
        assert!(display.contains("search failed"));
        assert!(display.contains("ripgrep"));
    }

    #[test]
    fn test_fql_error_execution_display_without_source() {
        let exec_err = ExecutionError::new("timeout".to_string(), None);
        let err = FqlError::Execution(exec_err);

        let display = format!("{}", err);
        assert!(display.contains("Execution error"));
        assert!(display.contains("timeout"));
    }

    #[test]
    fn test_fql_error_invalid_field_display() {
        let err = FqlError::InvalidField("unknown_field".to_string());

        let display = format!("{}", err);
        assert!(display.contains("Invalid field"));
        assert!(display.contains("unknown_field"));
    }

    #[test]
    fn test_fql_error_invalid_operator_display() {
        let err = FqlError::InvalidOperator("~=".to_string());

        let display = format!("{}", err);
        assert!(display.contains("Invalid operator"));
        assert!(display.contains("~="));
    }

    #[test]
    fn test_fql_error_clone() {
        let err = FqlError::InvalidField("test".to_string());
        let cloned = err.clone();

        assert_eq!(err, cloned);
    }

    #[test]
    fn test_fql_error_variants() {
        let parse = FqlError::Parse(ParseError::new("err".to_string(), Span::new(0, 1)));
        assert!(matches!(parse, FqlError::Parse(_)));

        let exec = FqlError::Execution(ExecutionError::new("err".to_string(), None));
        assert!(matches!(exec, FqlError::Execution(_)));

        let field = FqlError::InvalidField("field".to_string());
        assert!(matches!(field, FqlError::InvalidField(_)));

        let op = FqlError::InvalidOperator("op".to_string());
        assert!(matches!(op, FqlError::InvalidOperator(_)));

        let pattern = FqlError::InvalidPattern("pattern".to_string());
        assert!(matches!(pattern, FqlError::InvalidPattern(_)));
    }

    #[test]
    fn test_parse_error_serialization() {
        let err = ParseError::new("test".to_string(), Span::new(0, 5));
        let json = serde_json::to_string(&err).unwrap();
        let deserialized: ParseError = serde_json::from_str(&json).unwrap();
        assert_eq!(err, deserialized);
    }

    #[test]
    fn test_execution_error_serialization() {
        let err = ExecutionError::new("test".to_string(), Some("source".to_string()));
        let json = serde_json::to_string(&err).unwrap();
        let deserialized: ExecutionError = serde_json::from_str(&json).unwrap();
        assert_eq!(err, deserialized);
    }

    #[test]
    fn test_fql_error_serialization() {
        let err = FqlError::InvalidField("path".to_string());
        let json = serde_json::to_string(&err).unwrap();
        let deserialized: FqlError = serde_json::from_str(&json).unwrap();
        assert_eq!(err, deserialized);
    }

    #[test]
    fn test_result_type_alias() {
        fn returns_ok() -> Result<i32> {
            Ok(42)
        }

        fn returns_err() -> Result<i32> {
            Err(FqlError::InvalidField("test".to_string()))
        }

        assert!(returns_ok().is_ok());
        assert!(returns_err().is_err());
    }
}
