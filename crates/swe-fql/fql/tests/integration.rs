//! Integration tests for the FQL facade crate
//! Tests the public API and re-exports

use fql::*;

// ============================================================================
// Re-export Verification Tests
// ============================================================================

#[test]
fn test_common_types_accessible() {
    // Token types
    let token = Token::new(TokenKind::Identifier, "test".to_string(), 0, 4);
    assert_eq!(token.value, "test");

    // Span
    let span = fql_common::Span::new(0, 10);
    assert_eq!(span.start, 0);
    assert_eq!(span.end, 10);
}

#[test]
fn test_ast_types_accessible() {
    // FieldExpr
    let expr = FieldExpr::new(
        "path".to_string(),
        fql_common::FieldOperator::Matches,
        "*.rs".to_string(),
    );
    assert_eq!(expr.field, "path");

    // TextSearch
    let search = TextSearch::new("query".to_string(), true);
    assert!(search.is_phrase);

    // BinaryOp
    let binary = BinaryOp::new(
        fql_common::BinaryOperator::And,
        AstNode::TextSearch(TextSearch::new("a".to_string(), false)),
        AstNode::TextSearch(TextSearch::new("b".to_string(), false)),
    );
    assert!(matches!(binary.operator, fql_common::BinaryOperator::And));

    // UnaryOp
    let unary = UnaryOp::new(
        fql_common::UnaryOperator::Not,
        AstNode::TextSearch(TextSearch::new("x".to_string(), false)),
    );
    assert!(matches!(unary.operator, fql_common::UnaryOperator::Not));
}

#[test]
fn test_value_types_accessible() {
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
fn test_result_types_accessible() {
    // QueryResult
    let result = QueryResult::empty();
    assert!(result.matches.is_empty());

    // FileMatch
    let file_match = FileMatch::new("test.rs".to_string(), vec![]);
    assert_eq!(file_match.path, "test.rs");

    // LineMatch
    let line_match = LineMatch::new(1, "content".to_string(), vec![]);
    assert_eq!(line_match.line_number, 1);
}

#[test]
fn test_error_types_accessible() {
    // ParseError
    let parse_err = ParseError::new("error".to_string(), fql_common::Span::new(0, 1));
    assert_eq!(parse_err.message, "error");

    // ExecutionError
    let exec_err = ExecutionError::new("error".to_string(), Some("source".to_string()));
    assert_eq!(exec_err.message, "error");

    // FqlError variants
    let _field_err = FqlError::InvalidField("test".to_string());
    let _op_err = FqlError::InvalidOperator("test".to_string());
}

#[test]
fn test_api_types_accessible() {
    // QueryOptions
    let opts = QueryOptions::new()
        .with_limit(100)
        .with_offset(10)
        .with_include_hidden(true);

    assert_eq!(opts.limit, Some(100));
    assert_eq!(opts.offset, Some(10));
    assert!(opts.include_hidden);
}

// ============================================================================
// Fql Facade Tests
// ============================================================================

#[test]
fn test_fql_creation() {
    let fql = Fql::new();
    let _ = fql; // Just verify it compiles and runs
}

#[test]
fn test_fql_default() {
    let fql = Fql::default();
    let _ = fql;
}

#[test]
fn test_fql_execute() {
    let fql = Fql::new();
    let ast = AstNode::TextSearch(TextSearch::new("test".to_string(), false));

    let result = fql.execute(&ast);
    assert!(result.is_ok());
}

#[test]
fn test_fql_explain() {
    let fql = Fql::new();
    let ast = AstNode::FieldExpr(FieldExpr::new(
        "path".to_string(),
        fql_common::FieldOperator::Matches,
        "*.rs".to_string(),
    ));

    let explanation = fql.explain(&ast);
    assert!(!explanation.is_empty());
    assert!(explanation.contains("execution plan"));
}

// ============================================================================
// Complex Integration Scenarios
// ============================================================================

#[test]
fn test_build_and_execute_complex_query() {
    let fql = Fql::new();

    // Build: (path:src/**/*.rs AND content:fn) OR (path:tests/**/*.rs AND content:test)
    let src_path = AstNode::FieldExpr(FieldExpr::new(
        "path".to_string(),
        fql_common::FieldOperator::Matches,
        "src/**/*.rs".to_string(),
    ));
    let fn_content = AstNode::TextSearch(TextSearch::new("fn".to_string(), false));

    let tests_path = AstNode::FieldExpr(FieldExpr::new(
        "path".to_string(),
        fql_common::FieldOperator::Matches,
        "tests/**/*.rs".to_string(),
    ));
    let test_content = AstNode::TextSearch(TextSearch::new("test".to_string(), false));

    let src_and_fn = AstNode::BinaryOp(Box::new(BinaryOp::new(
        fql_common::BinaryOperator::And,
        src_path,
        fn_content,
    )));

    let tests_and_test = AstNode::BinaryOp(Box::new(BinaryOp::new(
        fql_common::BinaryOperator::And,
        tests_path,
        test_content,
    )));

    let combined = AstNode::BinaryOp(Box::new(BinaryOp::new(
        fql_common::BinaryOperator::Or,
        src_and_fn,
        tests_and_test,
    )));

    let result = fql.execute(&combined);
    assert!(result.is_ok());

    let explanation = fql.explain(&combined);
    assert!(explanation.contains("Or operation"));
    assert!(explanation.contains("And operation"));
}

#[test]
fn test_query_result_structure() {
    // Build a complete QueryResult manually to verify structure
    let highlight = fql_common::Highlight::new(0, 5);
    let line_match = LineMatch::new(10, "fn test()".to_string(), vec![highlight]);
    let file_match = FileMatch::new("src/lib.rs".to_string(), vec![line_match]);
    let result = QueryResult::new(vec![file_match], 1, false);

    assert_eq!(result.matches.len(), 1);
    assert_eq!(result.total_count, 1);
    assert!(!result.truncated);
    assert_eq!(result.matches[0].path, "src/lib.rs");
    assert_eq!(result.matches[0].line_matches.len(), 1);
    assert_eq!(result.matches[0].line_matches[0].line_number, 10);
    assert_eq!(result.matches[0].line_matches[0].highlights.len(), 1);
}

#[test]
fn test_error_handling() {
    // Test that errors can be created and formatted
    let parse_err = FqlError::Parse(ParseError::new(
        "unexpected token".to_string(),
        fql_common::Span::new(5, 10),
    ));
    let display = format!("{}", parse_err);
    assert!(display.contains("Parse error"));

    let exec_err = FqlError::Execution(ExecutionError::new(
        "search failed".to_string(),
        Some("ripgrep".to_string()),
    ));
    let display = format!("{}", exec_err);
    assert!(display.contains("Execution error"));
}

// ============================================================================
// SPI Trait Re-export Tests
// ============================================================================

#[test]
fn test_spi_traits_accessible() {
    // These are compile-time checks - if they compile, the traits are accessible
    fn _requires_content_searcher<T: ContentSearcher>(_: T) {}
    fn _requires_path_matcher<T: PathMatcher>(_: T) {}
    fn _requires_metadata_provider<T: MetadataProvider>(_: T) {}
    fn _requires_symbol_searcher<T: SymbolSearcher>(_: T) {}
    fn _requires_ast_provider<T: AstProvider>(_: T) {}
}

// ============================================================================
// Serialization Round-trip Tests
// ============================================================================

#[test]
fn test_ast_serialization_roundtrip() {
    let original = AstNode::FieldExpr(FieldExpr::new(
        "path".to_string(),
        fql_common::FieldOperator::Matches,
        "**/*.rs".to_string(),
    ));

    let json = serde_json::to_string(&original).unwrap();
    let deserialized: AstNode = serde_json::from_str(&json).unwrap();

    assert_eq!(original, deserialized);
}

#[test]
fn test_query_result_serialization_roundtrip() {
    let result = QueryResult::new(
        vec![FileMatch::new(
            "test.rs".to_string(),
            vec![LineMatch::new(1, "fn main()".to_string(), vec![])],
        )],
        1,
        false,
    );

    let json = serde_json::to_string(&result).unwrap();
    let deserialized: QueryResult = serde_json::from_str(&json).unwrap();

    assert_eq!(result, deserialized);
}

#[test]
fn test_error_serialization_roundtrip() {
    let error = FqlError::InvalidField("unknown".to_string());

    let json = serde_json::to_string(&error).unwrap();
    let deserialized: FqlError = serde_json::from_str(&json).unwrap();

    assert_eq!(error, deserialized);
}
