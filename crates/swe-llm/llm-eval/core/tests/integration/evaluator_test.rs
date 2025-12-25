/// Integration tests for evaluator providers
///
/// These tests verify evaluator configuration and functionality.

use llm_eval_core::evaluators::{ContainsEvaluator, ExactMatchEvaluator};
use llm_eval_spi::EvaluatorProvider;

// =============================================================================
// ExactMatchEvaluator Tests
// =============================================================================

#[test]
fn test_exact_match_name() {
    let evaluator = ExactMatchEvaluator::new();
    assert_eq!(evaluator.name(), "exact_match");
}

#[test]
fn test_exact_match_success() {
    let evaluator = ExactMatchEvaluator::new();
    let score = evaluator.evaluate("hello world", Some("hello world"), None).unwrap();
    assert_eq!(score, 1.0);
}

#[test]
fn test_exact_match_failure() {
    let evaluator = ExactMatchEvaluator::new();
    let score = evaluator.evaluate("hello world", Some("hello"), None).unwrap();
    assert_eq!(score, 0.0);
}

#[test]
fn test_exact_match_case_sensitive() {
    let evaluator = ExactMatchEvaluator::new();
    let score = evaluator.evaluate("Hello World", Some("hello world"), None).unwrap();
    assert_eq!(score, 0.0);
}

#[test]
fn test_exact_match_case_insensitive() {
    let evaluator = ExactMatchEvaluator::with_case_sensitivity(false);
    let score = evaluator.evaluate("Hello World", Some("hello world"), None).unwrap();
    assert_eq!(score, 1.0);
}

#[test]
fn test_exact_match_empty_strings() {
    let evaluator = ExactMatchEvaluator::new();
    let score = evaluator.evaluate("", Some(""), None).unwrap();
    assert_eq!(score, 1.0);
}

#[test]
fn test_exact_match_whitespace() {
    let evaluator = ExactMatchEvaluator::new();
    let score = evaluator.evaluate("  hello  ", Some("hello"), None).unwrap();
    assert_eq!(score, 0.0);
}

#[test]
fn test_exact_match_missing_expected() {
    let evaluator = ExactMatchEvaluator::new();
    let result = evaluator.evaluate("hello", None, None);
    assert!(result.is_err());
}

// =============================================================================
// ContainsEvaluator Tests
// =============================================================================

#[test]
fn test_contains_name() {
    let evaluator = ContainsEvaluator::new();
    assert_eq!(evaluator.name(), "contains");
}

#[test]
fn test_contains_success() {
    let evaluator = ContainsEvaluator::new();
    let score = evaluator.evaluate("hello world", Some("world"), None).unwrap();
    assert_eq!(score, 1.0);
}

#[test]
fn test_contains_failure() {
    let evaluator = ContainsEvaluator::new();
    let score = evaluator.evaluate("hello world", Some("foo"), None).unwrap();
    assert_eq!(score, 0.0);
}

#[test]
fn test_contains_case_sensitive() {
    let evaluator = ContainsEvaluator::new();
    let score = evaluator.evaluate("Hello World", Some("WORLD"), None).unwrap();
    assert_eq!(score, 0.0);
}

#[test]
fn test_contains_case_insensitive() {
    let evaluator = ContainsEvaluator::with_case_sensitivity(false);
    let score = evaluator.evaluate("Hello World", Some("WORLD"), None).unwrap();
    assert_eq!(score, 1.0);
}

#[test]
fn test_contains_partial_match() {
    let evaluator = ContainsEvaluator::new();
    let score = evaluator.evaluate("The answer is 42", Some("42"), None).unwrap();
    assert_eq!(score, 1.0);
}

#[test]
fn test_contains_at_start() {
    let evaluator = ContainsEvaluator::new();
    let score = evaluator.evaluate("hello world", Some("hello"), None).unwrap();
    assert_eq!(score, 1.0);
}

#[test]
fn test_contains_at_end() {
    let evaluator = ContainsEvaluator::new();
    let score = evaluator.evaluate("hello world", Some("world"), None).unwrap();
    assert_eq!(score, 1.0);
}

#[test]
fn test_contains_missing_expected() {
    let evaluator = ContainsEvaluator::new();
    let result = evaluator.evaluate("hello", None, None);
    assert!(result.is_err());
}

#[test]
fn test_contains_empty_expected() {
    let evaluator = ContainsEvaluator::new();
    let score = evaluator.evaluate("hello world", Some(""), None).unwrap();
    assert_eq!(score, 1.0); // Empty string is contained in everything
}

// =============================================================================
// Cross-Evaluator Tests
// =============================================================================

#[test]
fn test_evaluators_have_unique_names() {
    let exact = ExactMatchEvaluator::new();
    let contains = ContainsEvaluator::new();

    assert_ne!(exact.name(), contains.name());
}

#[test]
fn test_both_evaluators_default() {
    let exact = ExactMatchEvaluator::default();
    let contains = ContainsEvaluator::default();

    // Both should be case sensitive by default
    let exact_score = exact.evaluate("Hello", Some("hello"), None).unwrap();
    let contains_score = contains.evaluate("Hello", Some("hello"), None).unwrap();

    assert_eq!(exact_score, 0.0);
    assert_eq!(contains_score, 0.0);
}

// =============================================================================
// Edge Case Tests
// =============================================================================

#[test]
fn test_unicode_content() {
    let evaluator = ExactMatchEvaluator::new();
    let score = evaluator.evaluate("Hello, 世界!", Some("Hello, 世界!"), None).unwrap();
    assert_eq!(score, 1.0);

    let evaluator = ContainsEvaluator::new();
    let score = evaluator.evaluate("Hello, 世界!", Some("世界"), None).unwrap();
    assert_eq!(score, 1.0);
}

#[test]
fn test_multiline_content() {
    let evaluator = ContainsEvaluator::new();
    let score = evaluator.evaluate(
        "Line 1\nLine 2\nLine 3",
        Some("Line 2"),
        None,
    ).unwrap();
    assert_eq!(score, 1.0);
}

#[test]
fn test_special_characters() {
    let evaluator = ExactMatchEvaluator::new();
    let score = evaluator.evaluate("a+b*c/d", Some("a+b*c/d"), None).unwrap();
    assert_eq!(score, 1.0);
}
