/// Integration tests for DefaultEvaluationService
///
/// These tests verify the evaluation service layer functionality.

use llm_eval_api::EvaluationService;
use llm_eval_common::{EvaluationCriteria, EvaluatorType, TestCase, Winner};
use llm_eval_core::DefaultEvaluationService;
use std::collections::HashMap;

// =============================================================================
// Helper Functions
// =============================================================================

fn create_test_case(id: &str, input: &str, expected: Option<&str>) -> TestCase {
    TestCase {
        id: id.to_string(),
        input: input.to_string(),
        expected_output: expected.map(|s| s.to_string()),
        context: None,
        metadata: HashMap::new(),
    }
}

fn exact_match_criterion(name: &str, weight: f32) -> EvaluationCriteria {
    EvaluationCriteria {
        name: name.to_string(),
        description: "Exact match criterion".to_string(),
        weight,
        evaluator_type: EvaluatorType::ExactMatch,
    }
}

fn contains_criterion(name: &str, weight: f32) -> EvaluationCriteria {
    EvaluationCriteria {
        name: name.to_string(),
        description: "Contains criterion".to_string(),
        weight,
        evaluator_type: EvaluatorType::Contains,
    }
}

// =============================================================================
// Service Creation Tests
// =============================================================================

#[test]
fn test_service_creation() {
    let _service = DefaultEvaluationService::new();
    // Service created successfully
}

#[test]
fn test_service_default() {
    let _service = DefaultEvaluationService::default();
    // Service created successfully
}

// =============================================================================
// Evaluate Tests
// =============================================================================

#[tokio::test]
async fn test_evaluate_exact_match_success() {
    let service = DefaultEvaluationService::new();
    let test_case = create_test_case("test1", "What is 2+2?", Some("4"));

    let criteria = vec![exact_match_criterion("exact", 1.0)];

    let result = service.evaluate(&test_case, "4", &criteria).await.unwrap();

    assert_eq!(result.test_case_id, "test1");
    assert_eq!(result.overall_score, 1.0);
    assert_eq!(result.scores.len(), 1);
    assert_eq!(result.scores[0].score, 1.0);
}

#[tokio::test]
async fn test_evaluate_exact_match_failure() {
    let service = DefaultEvaluationService::new();
    let test_case = create_test_case("test1", "What is 2+2?", Some("4"));

    let criteria = vec![exact_match_criterion("exact", 1.0)];

    let result = service.evaluate(&test_case, "5", &criteria).await.unwrap();

    assert_eq!(result.overall_score, 0.0);
}

#[tokio::test]
async fn test_evaluate_contains_success() {
    let service = DefaultEvaluationService::new();
    let test_case = create_test_case("test1", "What is 2+2?", Some("4"));

    let criteria = vec![contains_criterion("contains", 1.0)];

    let result = service
        .evaluate(&test_case, "The answer is 4", &criteria)
        .await
        .unwrap();

    assert_eq!(result.overall_score, 1.0);
}

#[tokio::test]
async fn test_evaluate_contains_failure() {
    let service = DefaultEvaluationService::new();
    let test_case = create_test_case("test1", "What is 2+2?", Some("4"));

    let criteria = vec![contains_criterion("contains", 1.0)];

    let result = service
        .evaluate(&test_case, "The answer is five", &criteria)
        .await
        .unwrap();

    assert_eq!(result.overall_score, 0.0);
}

// =============================================================================
// Multiple Criteria Tests
// =============================================================================

#[tokio::test]
async fn test_evaluate_multiple_criteria() {
    let service = DefaultEvaluationService::new();
    let test_case = create_test_case("test1", "What is 2+2?", Some("4"));

    let criteria = vec![
        exact_match_criterion("exact", 0.5),
        contains_criterion("contains", 0.5),
    ];

    // Exact match fails, contains passes
    let result = service
        .evaluate(&test_case, "The answer is 4", &criteria)
        .await
        .unwrap();

    assert_eq!(result.scores.len(), 2);
    // Overall should be weighted average: (0.0 * 0.5 + 1.0 * 0.5) / 1.0 = 0.5
    assert!((result.overall_score - 0.5).abs() < 0.01);
}

#[tokio::test]
async fn test_evaluate_weighted_criteria() {
    let service = DefaultEvaluationService::new();
    let test_case = create_test_case("test1", "What is 2+2?", Some("4"));

    let criteria = vec![
        exact_match_criterion("exact", 0.8),  // High weight
        contains_criterion("contains", 0.2),  // Low weight
    ];

    // Both pass
    let result = service.evaluate(&test_case, "4", &criteria).await.unwrap();
    assert!((result.overall_score - 1.0).abs() < 0.01);

    // Only contains passes
    let result = service
        .evaluate(&test_case, "The answer is 4", &criteria)
        .await
        .unwrap();
    // Weighted average: (0.0 * 0.8 + 1.0 * 0.2) / 1.0 = 0.2
    assert!((result.overall_score - 0.2).abs() < 0.01);
}

// =============================================================================
// Compare Tests
// =============================================================================

#[tokio::test]
async fn test_compare_model_a_wins() {
    let service = DefaultEvaluationService::new();
    let test_case = create_test_case("test1", "What is 2+2?", Some("4"));

    let criteria = vec![exact_match_criterion("exact", 1.0)];

    let result = service
        .compare(&test_case, "4", "5", &criteria)
        .await
        .unwrap();

    assert_eq!(result.winner, Some(Winner::ModelA));
}

#[tokio::test]
async fn test_compare_model_b_wins() {
    let service = DefaultEvaluationService::new();
    let test_case = create_test_case("test1", "What is 2+2?", Some("4"));

    let criteria = vec![exact_match_criterion("exact", 1.0)];

    let result = service
        .compare(&test_case, "5", "4", &criteria)
        .await
        .unwrap();

    assert_eq!(result.winner, Some(Winner::ModelB));
}

#[tokio::test]
async fn test_compare_tie() {
    let service = DefaultEvaluationService::new();
    let test_case = create_test_case("test1", "What is 2+2?", Some("4"));

    let criteria = vec![exact_match_criterion("exact", 1.0)];

    // Both outputs are correct
    let result = service
        .compare(&test_case, "4", "4", &criteria)
        .await
        .unwrap();

    assert_eq!(result.winner, Some(Winner::Tie));
}

#[tokio::test]
async fn test_compare_both_fail() {
    let service = DefaultEvaluationService::new();
    let test_case = create_test_case("test1", "What is 2+2?", Some("4"));

    let criteria = vec![exact_match_criterion("exact", 1.0)];

    // Both outputs are wrong - should be a tie at 0
    let result = service
        .compare(&test_case, "5", "6", &criteria)
        .await
        .unwrap();

    assert_eq!(result.winner, Some(Winner::Tie));
}

// =============================================================================
// Error Handling Tests
// =============================================================================

#[tokio::test]
async fn test_evaluate_empty_criteria() {
    let service = DefaultEvaluationService::new();
    let test_case = create_test_case("test1", "What is 2+2?", Some("4"));

    let criteria: Vec<EvaluationCriteria> = vec![];

    let result = service.evaluate(&test_case, "4", &criteria).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_evaluate_unknown_evaluator_type() {
    let service = DefaultEvaluationService::new();
    let test_case = create_test_case("test1", "What is 2+2?", Some("4"));

    let criteria = vec![EvaluationCriteria {
        name: "custom".to_string(),
        description: "Custom criterion".to_string(),
        weight: 1.0,
        evaluator_type: EvaluatorType::Custom("nonexistent".to_string()),
    }];

    let result = service.evaluate(&test_case, "4", &criteria).await;
    assert!(result.is_err());
}

// =============================================================================
// Result Structure Tests
// =============================================================================

#[tokio::test]
async fn test_result_contains_all_scores() {
    let service = DefaultEvaluationService::new();
    let test_case = create_test_case("test1", "What is 2+2?", Some("4"));

    let criteria = vec![
        exact_match_criterion("criterion_1", 0.5),
        contains_criterion("criterion_2", 0.5),
    ];

    let result = service.evaluate(&test_case, "4", &criteria).await.unwrap();

    assert_eq!(result.scores.len(), 2);

    let score_names: Vec<_> = result.scores.iter().map(|s| &s.metric).collect();
    assert!(score_names.contains(&&"criterion_1".to_string()));
    assert!(score_names.contains(&&"criterion_2".to_string()));
}

#[tokio::test]
async fn test_result_includes_latency() {
    let service = DefaultEvaluationService::new();
    let test_case = create_test_case("test1", "What is 2+2?", Some("4"));

    let criteria = vec![exact_match_criterion("exact", 1.0)];

    let result = service.evaluate(&test_case, "4", &criteria).await.unwrap();

    // Latency should be a small positive number
    assert!(result.latency_ms >= 0);
}

#[tokio::test]
async fn test_result_includes_output_and_expected() {
    let service = DefaultEvaluationService::new();
    let test_case = create_test_case("test1", "What is 2+2?", Some("4"));

    let criteria = vec![exact_match_criterion("exact", 1.0)];

    let result = service.evaluate(&test_case, "my output", &criteria).await.unwrap();

    assert_eq!(result.output, "my output");
    assert_eq!(result.expected, Some("4".to_string()));
}
