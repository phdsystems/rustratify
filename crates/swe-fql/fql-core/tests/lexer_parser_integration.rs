//! Integration tests for lexer and parser working together

use fql_common::{AstNode, BinaryOperator, FieldOperator, UnaryOperator};
use fql_core::{Lexer, Parser};

/// Helper to parse a query string into an AST
fn parse_query(query: &str) -> Result<AstNode, String> {
    let mut lexer = Lexer::new(query.to_string());
    let tokens = lexer.tokenize().map_err(|e| format!("{:?}", e))?;
    let mut parser = Parser::new(tokens);
    parser.parse().map_err(|e| format!("{:?}", e))
}

// ============================================================================
// Simple Field Expression Tests
// ============================================================================

#[test]
fn test_simple_field_with_glob() {
    let ast = parse_query("path:\"*.rs\"").unwrap();

    if let AstNode::FieldExpr(expr) = ast {
        assert_eq!(expr.field, "path");
        assert_eq!(expr.operator, FieldOperator::Matches);
        assert_eq!(expr.value, "*.rs");
    } else {
        panic!("Expected FieldExpr, got {:?}", ast);
    }
}

#[test]
fn test_field_with_exact_value() {
    let ast = parse_query("ext:\"rs\"").unwrap();

    if let AstNode::FieldExpr(expr) = ast {
        assert_eq!(expr.field, "ext");
        assert_eq!(expr.operator, FieldOperator::Equals);
        assert_eq!(expr.value, "rs");
    } else {
        panic!("Expected FieldExpr");
    }
}

#[test]
fn test_field_with_regex() {
    let ast = parse_query("content:/fn\\s+main/").unwrap();

    if let AstNode::FieldExpr(expr) = ast {
        assert_eq!(expr.field, "content");
        assert_eq!(expr.operator, FieldOperator::Matches);
        assert!(expr.value.contains("fn"));
    } else {
        panic!("Expected FieldExpr for regex");
    }
}

#[test]
fn test_field_with_number() {
    let ast = parse_query("size:1024").unwrap();

    if let AstNode::FieldExpr(expr) = ast {
        assert_eq!(expr.field, "size");
        assert_eq!(expr.operator, FieldOperator::Equals);
        assert_eq!(expr.value, "1024");
    } else {
        panic!("Expected FieldExpr for number");
    }
}

// ============================================================================
// Binary Operations
// ============================================================================

#[test]
fn test_and_expression() {
    let ast = parse_query("path:\"*.rs\" AND content:/test/").unwrap();

    if let AstNode::BinaryOp(op) = ast {
        assert_eq!(op.operator, BinaryOperator::And);
        assert!(matches!(op.left, AstNode::FieldExpr(_)));
        assert!(matches!(op.right, AstNode::FieldExpr(_)));
    } else {
        panic!("Expected BinaryOp with And");
    }
}

#[test]
fn test_or_expression() {
    let ast = parse_query("ext:\"rs\" OR ext:\"ts\"").unwrap();

    if let AstNode::BinaryOp(op) = ast {
        assert_eq!(op.operator, BinaryOperator::Or);
    } else {
        panic!("Expected BinaryOp with Or");
    }
}

#[test]
fn test_not_expression() {
    let ast = parse_query("NOT ext:\"txt\"").unwrap();

    if let AstNode::UnaryOp(op) = ast {
        assert_eq!(op.operator, UnaryOperator::Not);
        assert!(matches!(op.operand, AstNode::FieldExpr(_)));
    } else {
        panic!("Expected UnaryOp with Not");
    }
}

#[test]
fn test_and_or_precedence() {
    // OR has lower precedence than AND, so:
    // a AND b OR c = (a AND b) OR c
    let ast = parse_query("path:\"a\" AND ext:\"b\" OR name:\"c\"").unwrap();

    if let AstNode::BinaryOp(op) = &ast {
        assert_eq!(op.operator, BinaryOperator::Or);
        // Left should be the AND expression
        assert!(matches!(&op.left, AstNode::BinaryOp(inner) if inner.operator == BinaryOperator::And));
    } else {
        panic!("Expected BinaryOp");
    }
}

// ============================================================================
// Parenthesized Expressions
// ============================================================================

#[test]
fn test_parenthesized_expression() {
    let ast = parse_query("(path:\"*.rs\" OR path:\"*.ts\") AND content:/import/").unwrap();

    if let AstNode::BinaryOp(op) = ast {
        assert_eq!(op.operator, BinaryOperator::And);
        // Left should be the OR expression (from parentheses)
        assert!(matches!(&op.left, AstNode::BinaryOp(inner) if inner.operator == BinaryOperator::Or));
        // Right should be the content field
        assert!(matches!(op.right, AstNode::FieldExpr(_)));
    } else {
        panic!("Expected BinaryOp");
    }
}

#[test]
fn test_nested_parentheses() {
    let ast = parse_query("((path:\"a\" OR path:\"b\") AND (ext:\"c\" OR ext:\"d\"))").unwrap();

    assert!(matches!(ast, AstNode::BinaryOp(_)));
}

// ============================================================================
// Multiple Conditions
// ============================================================================

#[test]
fn test_multiple_and_conditions() {
    let ast = parse_query("path:\"src\" AND ext:\"rs\" AND content:/pub/").unwrap();

    // Should create nested AND operations
    assert!(matches!(ast, AstNode::BinaryOp(_)));
}

#[test]
fn test_multiple_or_conditions() {
    let ast = parse_query("ext:\"rs\" OR ext:\"ts\" OR ext:\"js\"").unwrap();

    assert!(matches!(ast, AstNode::BinaryOp(_)));
}

#[test]
fn test_mixed_operators() {
    let ast = parse_query("NOT path:\"target\" AND (ext:\"rs\" OR ext:\"ts\")").unwrap();

    if let AstNode::BinaryOp(op) = &ast {
        assert_eq!(op.operator, BinaryOperator::And);
        assert!(matches!(&op.left, AstNode::UnaryOp(_)));
        assert!(matches!(&op.right, AstNode::BinaryOp(_)));
    } else {
        panic!("Expected BinaryOp");
    }
}

// ============================================================================
// Various Field Names
// ============================================================================

#[test]
fn test_path_field() {
    let ast = parse_query("path:\"**/*.rs\"").unwrap();
    if let AstNode::FieldExpr(expr) = ast {
        assert_eq!(expr.field, "path");
    } else {
        panic!("Expected FieldExpr");
    }
}

#[test]
fn test_name_field() {
    let ast = parse_query("name:\"main.rs\"").unwrap();
    if let AstNode::FieldExpr(expr) = ast {
        assert_eq!(expr.field, "name");
    } else {
        panic!("Expected FieldExpr");
    }
}

#[test]
fn test_ext_field() {
    let ast = parse_query("ext:\"rs\"").unwrap();
    if let AstNode::FieldExpr(expr) = ast {
        assert_eq!(expr.field, "ext");
    } else {
        panic!("Expected FieldExpr");
    }
}

#[test]
fn test_content_field() {
    let ast = parse_query("content:\"TODO\"").unwrap();
    if let AstNode::FieldExpr(expr) = ast {
        assert_eq!(expr.field, "content");
    } else {
        panic!("Expected FieldExpr");
    }
}

#[test]
fn test_lang_field() {
    let ast = parse_query("lang:\"rust\"").unwrap();
    if let AstNode::FieldExpr(expr) = ast {
        assert_eq!(expr.field, "lang");
    } else {
        panic!("Expected FieldExpr");
    }
}

// ============================================================================
// Case Insensitive Operators
// ============================================================================

#[test]
fn test_lowercase_and() {
    let ast = parse_query("a:1 and b:2").unwrap();
    assert!(matches!(ast, AstNode::BinaryOp(_)));
}

#[test]
fn test_lowercase_or() {
    let ast = parse_query("a:1 or b:2").unwrap();
    assert!(matches!(ast, AstNode::BinaryOp(_)));
}

#[test]
fn test_lowercase_not() {
    let ast = parse_query("not a:1").unwrap();
    assert!(matches!(ast, AstNode::UnaryOp(_)));
}

#[test]
fn test_mixed_case_operators() {
    let ast = parse_query("a:1 And b:2 Or c:3").unwrap();
    assert!(matches!(ast, AstNode::BinaryOp(_)));
}

// ============================================================================
// Edge Cases
// ============================================================================

#[test]
fn test_single_quotes() {
    let ast = parse_query("path:'*.rs'").unwrap();
    if let AstNode::FieldExpr(expr) = ast {
        assert_eq!(expr.value, "*.rs");
    } else {
        panic!("Expected FieldExpr");
    }
}

#[test]
fn test_escaped_quotes() {
    let ast = parse_query("content:\"say \\\"hello\\\"\"").unwrap();
    if let AstNode::FieldExpr(expr) = ast {
        assert!(expr.value.contains("hello"));
    } else {
        panic!("Expected FieldExpr");
    }
}

#[test]
fn test_whitespace_handling() {
    let ast1 = parse_query("path:\"*.rs\" AND content:\"test\"").unwrap();
    let ast2 = parse_query("path:\"*.rs\"  AND  content:\"test\"").unwrap();

    // Both should parse to equivalent structures
    assert!(matches!(ast1, AstNode::BinaryOp(_)));
    assert!(matches!(ast2, AstNode::BinaryOp(_)));
}

#[test]
fn test_complex_glob_pattern() {
    let ast = parse_query("path:\"**/tests/**/*.rs\"").unwrap();
    if let AstNode::FieldExpr(expr) = ast {
        assert_eq!(expr.value, "**/tests/**/*.rs");
        assert_eq!(expr.operator, FieldOperator::Matches);
    } else {
        panic!("Expected FieldExpr");
    }
}

#[test]
fn test_deeply_nested_expression() {
    let ast = parse_query("((a:1 OR b:2) AND (c:3 OR d:4)) OR NOT e:5").unwrap();
    assert!(matches!(ast, AstNode::BinaryOp(_)));
}
