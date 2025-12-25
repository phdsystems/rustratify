//! E2E tests for evaluation workflows
//!
//! These tests verify complete evaluation scenarios.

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

// =============================================================================
// Complete Evaluation Workflow Tests
// =============================================================================

#[tokio::test]
async fn test_math_question_evaluation() {
    let service = DefaultEvaluationService::new();

    // Create a batch of math test cases
    let test_cases = vec![
        create_test_case("math_1", "What is 2+2?", Some("4")),
        create_test_case("math_2", "What is 5*5?", Some("25")),
        create_test_case("math_3", "What is 10/2?", Some("5")),
    ];

    let criteria = vec![
        EvaluationCriteria {
            name: "exact_match".to_string(),
            description: "Check exact answer".to_string(),
            weight: 0.7,
            evaluator_type: EvaluatorType::ExactMatch,
        },
        EvaluationCriteria {
            name: "contains_answer".to_string(),
            description: "Check if answer is present".to_string(),
            weight: 0.3,
            evaluator_type: EvaluatorType::Contains,
        },
    ];

    // Simulate model outputs
    let outputs = vec!["4", "The answer is 25", "5"];

    let mut total_score = 0.0;
    for (i, test_case) in test_cases.iter().enumerate() {
        let result = service
            .evaluate(test_case, outputs[i], &criteria)
            .await
            .unwrap();
        total_score += result.overall_score;
    }

    let average_score = total_score / test_cases.len() as f32;
    assert!(average_score > 0.5, "Average score should be above 0.5");
}

#[tokio::test]
async fn test_qa_evaluation() {
    let service = DefaultEvaluationService::new();

    let test_case = create_test_case(
        "qa_1",
        "What is the capital of France?",
        Some("Paris"),
    );

    let criteria = vec![
        EvaluationCriteria {
            name: "exact".to_string(),
            description: "Exact match".to_string(),
            weight: 0.5,
            evaluator_type: EvaluatorType::ExactMatch,
        },
        EvaluationCriteria {
            name: "contains".to_string(),
            description: "Contains answer".to_string(),
            weight: 0.5,
            evaluator_type: EvaluatorType::Contains,
        },
    ];

    // Test different response styles
    let responses = vec![
        ("Paris", 1.0),                         // Exact match
        ("The capital of France is Paris.", 0.5), // Contains but not exact
        ("London", 0.0),                        // Wrong answer
    ];

    for (response, expected_min_score) in responses {
        let result = service.evaluate(&test_case, response, &criteria).await.unwrap();
        assert!(
            result.overall_score >= expected_min_score,
            "Response '{}' should have score >= {}",
            response,
            expected_min_score
        );
    }
}

#[tokio::test]
async fn test_model_comparison_workflow() {
    let service = DefaultEvaluationService::new();

    // Create test cases for comparison
    let test_cases = vec![
        create_test_case("cmp_1", "What is 1+1?", Some("2")),
        create_test_case("cmp_2", "What is 3+3?", Some("6")),
        create_test_case("cmp_3", "What is 5+5?", Some("10")),
    ];

    let criteria = vec![EvaluationCriteria {
        name: "exact".to_string(),
        description: "Exact match".to_string(),
        weight: 1.0,
        evaluator_type: EvaluatorType::ExactMatch,
    }];

    // Model A outputs (2 correct, 1 wrong)
    let model_a_outputs = vec!["2", "6", "11"];
    // Model B outputs (1 correct, 2 wrong)
    let model_b_outputs = vec!["2", "7", "11"];

    let mut model_a_wins = 0;
    let mut model_b_wins = 0;
    let mut ties = 0;

    for (i, test_case) in test_cases.iter().enumerate() {
        let result = service
            .compare(test_case, model_a_outputs[i], model_b_outputs[i], &criteria)
            .await
            .unwrap();

        match result.winner {
            Some(Winner::ModelA) => model_a_wins += 1,
            Some(Winner::ModelB) => model_b_wins += 1,
            Some(Winner::Tie) => ties += 1,
            None => {}
        }
    }

    // Model A should perform better overall
    assert!(
        model_a_wins >= model_b_wins,
        "Model A should have more wins: A={}, B={}, ties={}",
        model_a_wins,
        model_b_wins,
        ties
    );
}

#[tokio::test]
async fn test_code_output_evaluation() {
    let service = DefaultEvaluationService::new();

    let test_case = create_test_case(
        "code_1",
        "Write a function that returns 42",
        Some("42"),
    );

    let criteria = vec![EvaluationCriteria {
        name: "contains_answer".to_string(),
        description: "Output contains expected value".to_string(),
        weight: 1.0,
        evaluator_type: EvaluatorType::Contains,
    }];

    // Test various code outputs
    let outputs = vec![
        ("fn answer() -> i32 { 42 }", true),
        ("def answer(): return 42", true),
        ("function answer() { return 42; }", true),
        ("The answer is forty-two", false),
    ];

    for (output, should_pass) in outputs {
        let result = service.evaluate(&test_case, output, &criteria).await.unwrap();
        if should_pass {
            assert_eq!(result.overall_score, 1.0, "Output '{}' should pass", output);
        } else {
            assert_eq!(result.overall_score, 0.0, "Output '{}' should fail", output);
        }
    }
}

// =============================================================================
// Batch Evaluation Tests
// =============================================================================

#[tokio::test]
async fn test_batch_evaluation() {
    let service = DefaultEvaluationService::new();

    // Create many test cases
    let test_cases: Vec<TestCase> = (0..100)
        .map(|i| {
            create_test_case(
                &format!("batch_{}", i),
                &format!("Question {}", i),
                Some(&format!("Answer {}", i)),
            )
        })
        .collect();

    let criteria = vec![EvaluationCriteria {
        name: "contains".to_string(),
        description: "Contains answer".to_string(),
        weight: 1.0,
        evaluator_type: EvaluatorType::Contains,
    }];

    let mut success_count = 0;
    let mut fail_count = 0;

    for test_case in &test_cases {
        // Simulate 80% correct answers
        let output = if test_case.id.ends_with('0')
            || test_case.id.ends_with('1')
            || test_case.id.ends_with('2')
            || test_case.id.ends_with('3')
            || test_case.id.ends_with('4')
            || test_case.id.ends_with('5')
            || test_case.id.ends_with('6')
            || test_case.id.ends_with('7')
        {
            test_case.expected_output.as_ref().unwrap().clone()
        } else {
            "Wrong answer".to_string()
        };

        let result = service.evaluate(test_case, &output, &criteria).await.unwrap();
        if result.overall_score > 0.5 {
            success_count += 1;
        } else {
            fail_count += 1;
        }
    }

    // Should have approximately 80% success rate
    assert!(success_count > fail_count);
    assert!(success_count >= 70);
}

// =============================================================================
// Weighted Criteria Tests
// =============================================================================

#[tokio::test]
async fn test_heavily_weighted_criteria() {
    let service = DefaultEvaluationService::new();

    let test_case = create_test_case("weighted_1", "What is 2+2?", Some("4"));

    // Create criteria with very different weights
    let criteria = vec![
        EvaluationCriteria {
            name: "exact".to_string(),
            description: "Exact match".to_string(),
            weight: 0.9,
            evaluator_type: EvaluatorType::ExactMatch,
        },
        EvaluationCriteria {
            name: "contains".to_string(),
            description: "Contains".to_string(),
            weight: 0.1,
            evaluator_type: EvaluatorType::Contains,
        },
    ];

    // Output contains 4 but isn't exact match
    let result = service
        .evaluate(&test_case, "The answer is 4", &criteria)
        .await
        .unwrap();

    // Should have low score because exact match (weight 0.9) fails
    assert!(result.overall_score < 0.2);

    // Exact match should pass
    let result = service.evaluate(&test_case, "4", &criteria).await.unwrap();
    assert_eq!(result.overall_score, 1.0);
}

// =============================================================================
// Edge Case Tests
// =============================================================================

#[tokio::test]
async fn test_empty_output() {
    let service = DefaultEvaluationService::new();

    let test_case = create_test_case("empty_1", "Question?", Some("Answer"));

    let criteria = vec![EvaluationCriteria {
        name: "exact".to_string(),
        description: "Exact match".to_string(),
        weight: 1.0,
        evaluator_type: EvaluatorType::ExactMatch,
    }];

    let result = service.evaluate(&test_case, "", &criteria).await.unwrap();
    assert_eq!(result.overall_score, 0.0);
}

#[tokio::test]
async fn test_unicode_content() {
    let service = DefaultEvaluationService::new();

    let test_case = create_test_case("unicode_1", "Say hello in Japanese", Some("こんにちは"));

    let criteria = vec![EvaluationCriteria {
        name: "exact".to_string(),
        description: "Exact match".to_string(),
        weight: 1.0,
        evaluator_type: EvaluatorType::ExactMatch,
    }];

    let result = service
        .evaluate(&test_case, "こんにちは", &criteria)
        .await
        .unwrap();
    assert_eq!(result.overall_score, 1.0);
}

#[tokio::test]
async fn test_long_content() {
    let service = DefaultEvaluationService::new();

    // Generate long content
    let long_text: String = (0..1000).map(|i| format!("word{} ", i)).collect();
    let expected = "word500";

    let test_case = create_test_case("long_1", "Find word500", Some(expected));

    let criteria = vec![EvaluationCriteria {
        name: "contains".to_string(),
        description: "Contains".to_string(),
        weight: 1.0,
        evaluator_type: EvaluatorType::Contains,
    }];

    let result = service
        .evaluate(&test_case, &long_text, &criteria)
        .await
        .unwrap();
    assert_eq!(result.overall_score, 1.0);
}
