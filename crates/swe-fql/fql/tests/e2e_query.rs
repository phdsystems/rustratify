//! End-to-end tests for FQL query execution

use fql::{AstNode, BinaryOp, FieldExpr, Fql, QueryResult, TextSearch};
use fql_common::{BinaryOperator, FieldOperator};
use std::fs::{self, File};
use std::io::Write;
use tempfile::TempDir;

// ============================================================================
// Test Setup
// ============================================================================

/// Create a test directory with sample files for e2e testing
fn create_test_dir() -> TempDir {
    let dir = TempDir::new().unwrap();

    // Create directory structure
    fs::create_dir_all(dir.path().join("src")).unwrap();
    fs::create_dir_all(dir.path().join("tests")).unwrap();

    // Create Rust files
    let mut file = File::create(dir.path().join("src/main.rs")).unwrap();
    writeln!(file, "fn main() {{").unwrap();
    writeln!(file, "    println!(\"Hello, world!\");").unwrap();
    writeln!(file, "}}").unwrap();

    let mut file = File::create(dir.path().join("src/lib.rs")).unwrap();
    writeln!(file, "pub fn hello() -> &'static str {{").unwrap();
    writeln!(file, "    \"Hello\"").unwrap();
    writeln!(file, "}}").unwrap();

    // Create TypeScript file
    let mut file = File::create(dir.path().join("src/index.ts")).unwrap();
    writeln!(file, "export function greet(): string {{").unwrap();
    writeln!(file, "    return \"Hello\";").unwrap();
    writeln!(file, "}}").unwrap();

    // Create test file
    let mut file = File::create(dir.path().join("tests/test_main.rs")).unwrap();
    writeln!(file, "#[test]").unwrap();
    writeln!(file, "fn test_hello() {{").unwrap();
    writeln!(file, "    assert!(true);").unwrap();
    writeln!(file, "}}").unwrap();

    dir
}

// ============================================================================
// Executor Basic Tests
// ============================================================================

#[test]
fn test_executor_can_be_created() {
    let fql = Fql::new();
    // Just verify we can create it - unit struct is zero-sized
    let _ = &fql;
}

#[test]
fn test_executor_default() {
    let fql = Fql::default();
    let _ = &fql;
}

#[test]
fn test_execute_simple_field_expr() {
    let fql = Fql::new();

    let ast = AstNode::FieldExpr(FieldExpr::new(
        "path".to_string(),
        FieldOperator::Matches,
        "*.rs".to_string(),
    ));

    let result = fql.execute(&ast);
    assert!(result.is_ok());
}

#[test]
fn test_execute_text_search() {
    let fql = Fql::new();

    let ast = AstNode::TextSearch(TextSearch::new("hello world".to_string(), true));

    let result = fql.execute(&ast);
    assert!(result.is_ok());
}

#[test]
fn test_execute_binary_and() {
    let fql = Fql::new();

    let left = AstNode::FieldExpr(FieldExpr::new(
        "path".to_string(),
        FieldOperator::Matches,
        "*.rs".to_string(),
    ));
    let right = AstNode::TextSearch(TextSearch::new("fn".to_string(), false));

    let ast = AstNode::BinaryOp(Box::new(BinaryOp::new(BinaryOperator::And, left, right)));

    let result = fql.execute(&ast);
    assert!(result.is_ok());
}

#[test]
fn test_execute_binary_or() {
    let fql = Fql::new();

    let left = AstNode::FieldExpr(FieldExpr::new(
        "ext".to_string(),
        FieldOperator::Equals,
        "rs".to_string(),
    ));
    let right = AstNode::FieldExpr(FieldExpr::new(
        "ext".to_string(),
        FieldOperator::Equals,
        "ts".to_string(),
    ));

    let ast = AstNode::BinaryOp(Box::new(BinaryOp::new(BinaryOperator::Or, left, right)));

    let result = fql.execute(&ast);
    assert!(result.is_ok());
}

// ============================================================================
// Explain Functionality Tests
// ============================================================================

#[test]
fn test_explain_field_expr() {
    let fql = Fql::new();

    let ast = AstNode::FieldExpr(FieldExpr::new(
        "path".to_string(),
        FieldOperator::Matches,
        "**/*.rs".to_string(),
    ));

    let explanation = fql.explain(&ast);

    assert!(explanation.contains("Query execution plan"));
    assert!(explanation.contains("Field filter"));
    assert!(explanation.contains("path"));
}

#[test]
fn test_explain_text_search() {
    let fql = Fql::new();

    let ast = AstNode::TextSearch(TextSearch::new("test query".to_string(), true));

    let explanation = fql.explain(&ast);

    assert!(explanation.contains("Text search"));
    assert!(explanation.contains("test query"));
    assert!(explanation.contains("phrase: true"));
}

#[test]
fn test_explain_binary_op() {
    let fql = Fql::new();

    let left = AstNode::FieldExpr(FieldExpr::new(
        "path".to_string(),
        FieldOperator::Matches,
        "*.rs".to_string(),
    ));
    let right = AstNode::TextSearch(TextSearch::new("fn".to_string(), false));
    let ast = AstNode::BinaryOp(Box::new(BinaryOp::new(BinaryOperator::And, left, right)));

    let explanation = fql.explain(&ast);

    assert!(explanation.contains("And operation"));
    assert!(explanation.contains("Field filter"));
    assert!(explanation.contains("Text search"));
}

#[test]
fn test_explain_nested_expression() {
    let fql = Fql::new();

    // Build: (path:*.rs AND content:fn) OR ext:ts
    let path_expr = AstNode::FieldExpr(FieldExpr::new(
        "path".to_string(),
        FieldOperator::Matches,
        "*.rs".to_string(),
    ));
    let content_expr = AstNode::TextSearch(TextSearch::new("fn".to_string(), false));
    let ext_expr = AstNode::FieldExpr(FieldExpr::new(
        "ext".to_string(),
        FieldOperator::Equals,
        "ts".to_string(),
    ));

    let and_node = AstNode::BinaryOp(Box::new(BinaryOp::new(
        BinaryOperator::And,
        path_expr,
        content_expr,
    )));

    let or_node = AstNode::BinaryOp(Box::new(BinaryOp::new(BinaryOperator::Or, and_node, ext_expr)));

    let explanation = fql.explain(&or_node);

    assert!(explanation.contains("Or operation"));
    assert!(explanation.contains("And operation"));
}

// ============================================================================
// Query Result Tests
// ============================================================================

#[test]
fn test_query_result_empty() {
    let result = QueryResult::empty();

    assert!(result.matches.is_empty());
    assert_eq!(result.total_count, 0);
    assert!(!result.truncated);
}

#[test]
fn test_execute_returns_results_for_existing_files() {
    let dir = create_test_dir();
    let fql = Fql::with_root(dir.path());

    let ast = AstNode::FieldExpr(FieldExpr::new(
        "ext".to_string(),
        FieldOperator::Equals,
        "rs".to_string(),
    ));

    let result = fql.execute(&ast).unwrap();

    // Should find .rs files in our test directory
    assert!(!result.matches.is_empty());
    assert!(result.matches.len() >= 3); // main.rs, lib.rs, test_main.rs
}

// ============================================================================
// Complex Query Tests
// ============================================================================

#[test]
fn test_deeply_nested_query_with_valid_fields() {
    let dir = create_test_dir();
    let fql = Fql::with_root(dir.path());

    // Build: ((path:src/* AND ext:rs) OR (path:tests/* AND ext:rs)) AND NOT content:test
    let path_src = AstNode::FieldExpr(FieldExpr::new(
        "path".to_string(),
        FieldOperator::Contains,
        "src".to_string(),
    ));
    let ext_rs = AstNode::FieldExpr(FieldExpr::new(
        "ext".to_string(),
        FieldOperator::Equals,
        "rs".to_string(),
    ));
    let path_tests = AstNode::FieldExpr(FieldExpr::new(
        "path".to_string(),
        FieldOperator::Contains,
        "tests".to_string(),
    ));
    let ext_rs2 = AstNode::FieldExpr(FieldExpr::new(
        "ext".to_string(),
        FieldOperator::Equals,
        "rs".to_string(),
    ));
    let content_test = AstNode::FieldExpr(FieldExpr::new(
        "content".to_string(),
        FieldOperator::Contains,
        "#\\[test\\]".to_string(),
    ));

    let src_and_rs = AstNode::BinaryOp(Box::new(BinaryOp::new(BinaryOperator::And, path_src, ext_rs)));
    let tests_and_rs =
        AstNode::BinaryOp(Box::new(BinaryOp::new(BinaryOperator::And, path_tests, ext_rs2)));
    let src_or_tests =
        AstNode::BinaryOp(Box::new(BinaryOp::new(BinaryOperator::Or, src_and_rs, tests_and_rs)));

    let not_test = AstNode::UnaryOp(Box::new(fql_common::UnaryOp::new(
        fql_common::UnaryOperator::Not,
        content_test,
    )));

    let final_ast = AstNode::BinaryOp(Box::new(BinaryOp::new(
        BinaryOperator::And,
        src_or_tests,
        not_test,
    )));

    let result = fql.execute(&final_ast);
    assert!(result.is_ok());

    let explanation = fql.explain(&final_ast);
    assert!(explanation.contains("And operation"));
    assert!(explanation.contains("Or operation"));
    assert!(explanation.contains("Not operation"));
}

#[test]
fn test_all_field_operators_with_valid_field() {
    let fql = Fql::new();

    let operators = vec![
        (FieldOperator::Equals, "equals test"),
        (FieldOperator::Contains, "contains test"),
        (FieldOperator::Matches, "matches test"),
    ];

    for (op, desc) in operators {
        let ast = AstNode::FieldExpr(FieldExpr::new(
            "path".to_string(), // Use valid field name
            op.clone(),
            "value".to_string(),
        ));

        let result = fql.execute(&ast);
        assert!(result.is_ok(), "Failed for {}", desc);
    }
}

#[test]
fn test_supported_field_names() {
    let fql = Fql::new();

    // Test path-based fields with glob patterns
    let glob_fields = vec!["path", "name", "ext", "extension"];
    for field in glob_fields {
        let ast = AstNode::FieldExpr(FieldExpr::new(
            field.to_string(),
            FieldOperator::Matches,
            "*".to_string(),
        ));

        let result = fql.execute(&ast);
        assert!(result.is_ok(), "Failed for field: {}", field);
    }

    // Test content field with valid regex
    let ast = AstNode::FieldExpr(FieldExpr::new(
        "content".to_string(),
        FieldOperator::Matches,
        ".*".to_string(), // .* is valid regex
    ));
    let result = fql.execute(&ast);
    assert!(result.is_ok(), "Failed for field: content");

    // Test size field with numeric value
    let ast = AstNode::FieldExpr(FieldExpr::new(
        "size".to_string(),
        FieldOperator::Equals,
        "0".to_string(),
    ));
    let result = fql.execute(&ast);
    assert!(result.is_ok(), "Failed for field: size");
}

#[test]
fn test_invalid_field_returns_error() {
    let fql = Fql::new();

    // Test that unsupported fields return errors
    let unsupported_fields = vec!["invalid_field", "unknown", "foo"];

    for field in unsupported_fields {
        let ast = AstNode::FieldExpr(FieldExpr::new(
            field.to_string(),
            FieldOperator::Equals,
            "value".to_string(),
        ));

        let result = fql.execute(&ast);
        assert!(result.is_err(), "Should fail for invalid field: {}", field);
    }
}

// ============================================================================
// Edge Cases
// ============================================================================

#[test]
fn test_empty_field_value() {
    let fql = Fql::new();

    let ast = AstNode::FieldExpr(FieldExpr::new(
        "path".to_string(),
        FieldOperator::Equals,
        "".to_string(),
    ));

    let result = fql.execute(&ast);
    assert!(result.is_ok());
}

#[test]
fn test_special_characters_in_value() {
    let fql = Fql::new();

    let ast = AstNode::FieldExpr(FieldExpr::new(
        "path".to_string(),
        FieldOperator::Matches,
        "**/*.{rs,ts,js}".to_string(),
    ));

    let result = fql.execute(&ast);
    assert!(result.is_ok());
}

#[test]
fn test_unicode_in_query() {
    let fql = Fql::new();

    let ast = AstNode::TextSearch(TextSearch::new("こんにちは世界".to_string(), true));

    let result = fql.execute(&ast);
    assert!(result.is_ok());
}

#[test]
fn test_phrase_vs_non_phrase_search() {
    let fql = Fql::new();

    let phrase = AstNode::TextSearch(TextSearch::new("hello world".to_string(), true));
    let non_phrase = AstNode::TextSearch(TextSearch::new("hello world".to_string(), false));

    let phrase_result = fql.execute(&phrase);
    let non_phrase_result = fql.execute(&non_phrase);

    assert!(phrase_result.is_ok());
    assert!(non_phrase_result.is_ok());

    // Explain should show different phrase values
    let phrase_explain = fql.explain(&phrase);
    let non_phrase_explain = fql.explain(&non_phrase);

    assert!(phrase_explain.contains("phrase: true"));
    assert!(non_phrase_explain.contains("phrase: false"));
}

// ============================================================================
// Real Search Tests with TempDir
// ============================================================================

#[test]
fn test_find_rust_files() {
    let dir = create_test_dir();
    let fql = Fql::with_root(dir.path());

    let ast = AstNode::FieldExpr(FieldExpr::new(
        "ext".to_string(),
        FieldOperator::Equals,
        "rs".to_string(),
    ));

    let result = fql.execute(&ast).unwrap();

    assert!(!result.matches.is_empty());
    for file_match in &result.matches {
        assert!(file_match.path.ends_with(".rs"));
    }
}

#[test]
fn test_find_files_with_content() {
    let dir = create_test_dir();
    let fql = Fql::with_root(dir.path());

    // Find files containing "Hello"
    let ast = AstNode::FieldExpr(FieldExpr::new(
        "content".to_string(),
        FieldOperator::Contains,
        "Hello".to_string(),
    ));

    let result = fql.execute(&ast).unwrap();

    assert!(!result.matches.is_empty());
    // At least main.rs, lib.rs, and index.ts should contain "Hello"
    assert!(result.matches.len() >= 2);
}

#[test]
fn test_combined_path_and_content() {
    let dir = create_test_dir();
    let fql = Fql::with_root(dir.path());

    // Find .rs files containing "fn"
    let path_expr = AstNode::FieldExpr(FieldExpr::new(
        "ext".to_string(),
        FieldOperator::Equals,
        "rs".to_string(),
    ));
    let content_expr = AstNode::FieldExpr(FieldExpr::new(
        "content".to_string(),
        FieldOperator::Contains,
        "fn".to_string(),
    ));

    let ast = AstNode::BinaryOp(Box::new(BinaryOp::new(
        BinaryOperator::And,
        path_expr,
        content_expr,
    )));

    let result = fql.execute(&ast).unwrap();

    assert!(!result.matches.is_empty());
    for file_match in &result.matches {
        assert!(file_match.path.ends_with(".rs"));
    }
}

#[test]
fn test_or_extension_search() {
    let dir = create_test_dir();
    let fql = Fql::with_root(dir.path());

    // Find .rs OR .ts files
    let rs_expr = AstNode::FieldExpr(FieldExpr::new(
        "ext".to_string(),
        FieldOperator::Equals,
        "rs".to_string(),
    ));
    let ts_expr = AstNode::FieldExpr(FieldExpr::new(
        "ext".to_string(),
        FieldOperator::Equals,
        "ts".to_string(),
    ));

    let ast = AstNode::BinaryOp(Box::new(BinaryOp::new(BinaryOperator::Or, rs_expr, ts_expr)));

    let result = fql.execute(&ast).unwrap();

    assert!(result.matches.len() >= 4); // 3 .rs + 1 .ts

    let has_rs = result.matches.iter().any(|m| m.path.ends_with(".rs"));
    let has_ts = result.matches.iter().any(|m| m.path.ends_with(".ts"));

    assert!(has_rs, "Should find .rs files");
    assert!(has_ts, "Should find .ts files");
}

#[test]
fn test_not_operator_excludes() {
    let dir = create_test_dir();
    let fql = Fql::with_root(dir.path());

    // Find .rs files NOT in tests/
    let rs_expr = AstNode::FieldExpr(FieldExpr::new(
        "ext".to_string(),
        FieldOperator::Equals,
        "rs".to_string(),
    ));
    let tests_expr = AstNode::FieldExpr(FieldExpr::new(
        "path".to_string(),
        FieldOperator::Contains,
        "tests".to_string(),
    ));

    let not_tests = AstNode::UnaryOp(Box::new(fql_common::UnaryOp::new(
        fql_common::UnaryOperator::Not,
        tests_expr,
    )));

    let ast = AstNode::BinaryOp(Box::new(BinaryOp::new(BinaryOperator::And, rs_expr, not_tests)));

    let result = fql.execute(&ast).unwrap();

    // Should only find src/*.rs, not tests/*.rs
    assert!(!result.matches.is_empty());
    for file_match in &result.matches {
        assert!(
            !file_match.path.contains("tests"),
            "Should not include files from tests/: {}",
            file_match.path
        );
    }
}

#[test]
fn test_line_matches_with_highlights() {
    let dir = create_test_dir();
    let fql = Fql::with_root(dir.path());

    // Search for "fn" which should have highlights
    let ast = AstNode::FieldExpr(FieldExpr::new(
        "content".to_string(),
        FieldOperator::Contains,
        "fn".to_string(),
    ));

    let result = fql.execute(&ast).unwrap();

    assert!(!result.matches.is_empty());

    // At least one file should have line matches with highlights
    let has_highlights = result.matches.iter().any(|fm| {
        fm.line_matches
            .iter()
            .any(|lm| !lm.highlights.is_empty())
    });

    assert!(has_highlights, "Should have line matches with highlights");
}
