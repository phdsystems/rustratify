//! LLM Evaluation Module
//!
//! This module provides a comprehensive evaluation framework for LLM outputs
//! following the SEA (SPI-API-Core) pattern.
//!
//! # Architecture
//!
//! - `llm-eval-common`: Common types and error definitions
//! - `llm-eval-spi`: Service Provider Interface for evaluators
//! - `llm-eval-api`: API traits for evaluation services
//! - `llm-eval-core`: Core implementations of evaluators and services
//! - `llm-eval`: Facade providing convenient access to all functionality
//!
//! # Example
//!
//! ```rust
//! use llm_eval::{create_evaluation_service, TestCase, EvaluationCriteria, EvaluatorType};
//! use std::collections::HashMap;
//!
//! #[tokio::main]
//! async fn main() {
//!     let service = create_evaluation_service();
//!
//!     let test_case = TestCase {
//!         id: "test_1".to_string(),
//!         input: "What is 2+2?".to_string(),
//!         expected_output: Some("4".to_string()),
//!         context: None,
//!         metadata: HashMap::new(),
//!     };
//!
//!     let criteria = vec![
//!         EvaluationCriteria {
//!             name: "exact_match".to_string(),
//!             description: "Checks for exact match".to_string(),
//!             weight: 1.0,
//!             evaluator_type: EvaluatorType::ExactMatch,
//!         },
//!     ];
//!
//!     let result = service.evaluate(&test_case, "4", &criteria).await.unwrap();
//!     println!("Score: {}", result.overall_score);
//! }
//! ```

// Re-export common types
pub use llm_eval_common::{
    ComparisonResult, EvalError, EvalResult, EvaluationCriteria, EvaluationResult, EvaluatorType,
    MetricScore, TestCase, Winner,
};

// Re-export SPI traits
pub use llm_eval_spi::EvaluatorProvider;

// Re-export API traits
pub use llm_eval_api::EvaluationService;

// Re-export core implementations
pub use llm_eval_core::{ContainsEvaluator, DefaultEvaluationService, ExactMatchEvaluator};

use std::sync::Arc;

/// Creates a new evaluation service with default evaluators
///
/// # Returns
/// An Arc-wrapped evaluation service ready to use
///
/// # Example
///
/// ```rust
/// use llm_eval::create_evaluation_service;
///
/// let service = create_evaluation_service();
/// ```
pub fn create_evaluation_service() -> Arc<dyn EvaluationService> {
    Arc::new(DefaultEvaluationService::new())
}

/// Creates a new exact match evaluator
///
/// # Arguments
/// * `case_sensitive` - Whether the comparison should be case-sensitive
///
/// # Returns
/// An Arc-wrapped evaluator provider
pub fn create_exact_match_evaluator(case_sensitive: bool) -> Arc<dyn EvaluatorProvider> {
    Arc::new(ExactMatchEvaluator::with_case_sensitivity(case_sensitive))
}

/// Creates a new contains evaluator
///
/// # Arguments
/// * `case_sensitive` - Whether the comparison should be case-sensitive
///
/// # Returns
/// An Arc-wrapped evaluator provider
pub fn create_contains_evaluator(case_sensitive: bool) -> Arc<dyn EvaluatorProvider> {
    Arc::new(ContainsEvaluator::with_case_sensitivity(case_sensitive))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[tokio::test]
    async fn test_facade_evaluation() {
        let service = create_evaluation_service();

        let test_case = TestCase {
            id: "facade_test".to_string(),
            input: "Hello".to_string(),
            expected_output: Some("World".to_string()),
            context: None,
            metadata: HashMap::new(),
        };

        let criteria = vec![EvaluationCriteria {
            name: "contains".to_string(),
            description: "Contains check".to_string(),
            weight: 1.0,
            evaluator_type: EvaluatorType::Contains,
        }];

        let result = service
            .evaluate(&test_case, "Hello World", &criteria)
            .await
            .unwrap();

        assert_eq!(result.overall_score, 1.0);
    }

    #[test]
    fn test_create_evaluators() {
        let exact_match = create_exact_match_evaluator(true);
        assert_eq!(exact_match.name(), "exact_match");

        let contains = create_contains_evaluator(false);
        assert_eq!(contains.name(), "contains");
    }
}
