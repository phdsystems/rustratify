//! FQL - File Query Language
//!
//! A domain-specific query language for searching files and code.
//!
//! # Quick Start
//!
//! ```rust,ignore
//! use fql::Fql;
//!
//! let fql = Fql::new("/path/to/project");
//! let results = fql.query("path:src/*.ts AND content:useState").await?;
//! ```

// Re-export common types
pub use fql_common::{
    Token, TokenKind,
    AstNode, BinaryOp, UnaryOp, FieldExpr, TextSearch,
    Value, StringValue, RegexValue, GlobValue, RangeValue,
    QueryResult, FileMatch, LineMatch,
    FqlError, ParseError, ExecutionError,
};

// Re-export API traits
pub use fql_api::{QueryEngine, QueryOptions, ResultStream};

// Re-export SPI traits for implementors
pub use fql_spi::{
    ContentSearcher, PathMatcher, MetadataProvider,
    SymbolSearcher, AstProvider,
};

// Main entry point
pub use fql_core::Executor as Fql;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_reexport() {
        let token = Token::new(TokenKind::Identifier, "test".to_string(), 0, 4);
        assert_eq!(token.value, "test");
    }

    #[test]
    fn test_ast_node_reexport() {
        let expr = FieldExpr::new(
            "path".to_string(),
            fql_common::FieldOperator::Matches,
            "*.rs".to_string(),
        );
        let node = AstNode::FieldExpr(expr);
        assert!(matches!(node, AstNode::FieldExpr(_)));
    }

    #[test]
    fn test_binary_op_reexport() {
        let left = AstNode::TextSearch(TextSearch::new("foo".to_string(), false));
        let right = AstNode::TextSearch(TextSearch::new("bar".to_string(), false));
        let op = BinaryOp::new(fql_common::BinaryOperator::And, left, right);
        assert!(matches!(op.operator, fql_common::BinaryOperator::And));
    }

    #[test]
    fn test_unary_op_reexport() {
        let operand = AstNode::TextSearch(TextSearch::new("test".to_string(), false));
        let op = UnaryOp::new(fql_common::UnaryOperator::Not, operand);
        assert!(matches!(op.operator, fql_common::UnaryOperator::Not));
    }

    #[test]
    fn test_value_types_reexport() {
        let string_val = StringValue::new("test".to_string());
        assert_eq!(string_val.value, "test");

        let regex_val = RegexValue::new(r"\d+".to_string());
        assert_eq!(regex_val.pattern, r"\d+");

        let glob_val = GlobValue::new("**/*.rs".to_string());
        assert_eq!(glob_val.pattern, "**/*.rs");

        let range_val = RangeValue::new(Some("1".to_string()), Some("10".to_string()));
        assert!(range_val.start.is_some());
    }

    #[test]
    fn test_query_result_reexport() {
        let result = QueryResult::empty();
        assert!(result.matches.is_empty());
        assert_eq!(result.total_count, 0);
    }

    #[test]
    fn test_file_match_reexport() {
        let file = FileMatch::new("test.rs".to_string(), vec![]);
        assert_eq!(file.path, "test.rs");
    }

    #[test]
    fn test_line_match_reexport() {
        let line = LineMatch::new(1, "content".to_string(), vec![]);
        assert_eq!(line.line_number, 1);
    }

    #[test]
    fn test_error_types_reexport() {
        let parse_err = ParseError::new(
            "error".to_string(),
            fql_common::Span::new(0, 5),
        );
        assert_eq!(parse_err.message, "error");

        let exec_err = ExecutionError::new("error".to_string(), None);
        assert_eq!(exec_err.message, "error");
    }

    #[test]
    fn test_fql_error_variants() {
        let err = FqlError::InvalidField("test".to_string());
        assert!(matches!(err, FqlError::InvalidField(_)));
    }

    #[test]
    fn test_query_options_reexport() {
        let opts = QueryOptions::new()
            .with_limit(100)
            .with_offset(10);
        assert_eq!(opts.limit, Some(100));
        assert_eq!(opts.offset, Some(10));
    }

    #[test]
    fn test_fql_executor_creation() {
        let fql = Fql::new();
        // Just verify it can be created
        let _ = fql;
    }

    #[test]
    fn test_fql_executor_default() {
        let fql = Fql::default();
        let _ = fql;
    }
}
