use async_trait::async_trait;
use llm_eval_api::EvaluationService;
use llm_eval_common::{
    ComparisonResult, EvalError, EvalResult, EvaluationCriteria, EvaluationResult, EvaluatorType,
    MetricScore, TestCase, Winner,
};
use llm_eval_spi::EvaluatorProvider;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use crate::evaluators::{ContainsEvaluator, ExactMatchEvaluator};

/// Default implementation of the evaluation service
pub struct DefaultEvaluationService {
    evaluators: HashMap<EvaluatorType, Arc<dyn EvaluatorProvider>>,
}

impl DefaultEvaluationService {
    pub fn new() -> Self {
        let mut evaluators: HashMap<EvaluatorType, Arc<dyn EvaluatorProvider>> = HashMap::new();

        evaluators.insert(
            EvaluatorType::ExactMatch,
            Arc::new(ExactMatchEvaluator::new()),
        );
        evaluators.insert(
            EvaluatorType::Contains,
            Arc::new(ContainsEvaluator::new()),
        );

        Self { evaluators }
    }

    /// Register a custom evaluator
    pub fn register_evaluator(
        &mut self,
        evaluator_type: EvaluatorType,
        evaluator: Arc<dyn EvaluatorProvider>,
    ) {
        self.evaluators.insert(evaluator_type, evaluator);
    }

    fn get_evaluator(&self, evaluator_type: &EvaluatorType) -> EvalResult<&Arc<dyn EvaluatorProvider>> {
        self.evaluators.get(evaluator_type).ok_or_else(|| {
            EvalError::EvaluatorNotFound(format!("Evaluator not found: {:?}", evaluator_type))
        })
    }
}

impl Default for DefaultEvaluationService {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl EvaluationService for DefaultEvaluationService {
    async fn evaluate(
        &self,
        test_case: &TestCase,
        output: &str,
        criteria: &[EvaluationCriteria],
    ) -> EvalResult<EvaluationResult> {
        if criteria.is_empty() {
            return Err(EvalError::InvalidCriteria(
                "At least one criterion is required".to_string(),
            ));
        }

        let start = Instant::now();
        let mut scores = Vec::new();
        let mut total_weighted_score = 0.0;
        let mut total_weight = 0.0;

        for criterion in criteria {
            let evaluator = self.get_evaluator(&criterion.evaluator_type)?;

            let score = evaluator.evaluate(
                output,
                test_case.expected_output.as_deref(),
                test_case.context.as_deref(),
            )?;

            scores.push(MetricScore {
                metric: criterion.name.clone(),
                score,
                weight: criterion.weight,
                details: None,
            });

            total_weighted_score += score * criterion.weight;
            total_weight += criterion.weight;
        }

        let overall_score = if total_weight > 0.0 {
            total_weighted_score / total_weight
        } else {
            0.0
        };

        let latency_ms = start.elapsed().as_millis() as u64;

        Ok(EvaluationResult {
            test_case_id: test_case.id.clone(),
            output: output.to_string(),
            expected: test_case.expected_output.clone(),
            scores,
            overall_score,
            latency_ms,
        })
    }

    async fn compare(
        &self,
        test_case: &TestCase,
        output_a: &str,
        output_b: &str,
        criteria: &[EvaluationCriteria],
    ) -> EvalResult<ComparisonResult> {
        let result_a = self.evaluate(test_case, output_a, criteria).await?;
        let result_b = self.evaluate(test_case, output_b, criteria).await?;

        let winner = if (result_a.overall_score - result_b.overall_score).abs() < 0.01 {
            Some(Winner::Tie)
        } else if result_a.overall_score > result_b.overall_score {
            Some(Winner::ModelA)
        } else {
            Some(Winner::ModelB)
        };

        Ok(ComparisonResult {
            test_case_id: test_case.id.clone(),
            model_a: "model_a".to_string(),
            model_b: "model_b".to_string(),
            winner,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn create_test_case() -> TestCase {
        TestCase {
            id: "test_1".to_string(),
            input: "What is 2+2?".to_string(),
            expected_output: Some("4".to_string()),
            context: None,
            metadata: HashMap::new(),
        }
    }

    #[tokio::test]
    async fn test_evaluate_exact_match() {
        let service = DefaultEvaluationService::new();
        let test_case = create_test_case();

        let criteria = vec![EvaluationCriteria {
            name: "exact".to_string(),
            description: "Exact match test".to_string(),
            weight: 1.0,
            evaluator_type: EvaluatorType::ExactMatch,
        }];

        let result = service.evaluate(&test_case, "4", &criteria).await.unwrap();
        assert_eq!(result.overall_score, 1.0);
    }

    #[tokio::test]
    async fn test_evaluate_contains() {
        let service = DefaultEvaluationService::new();
        let test_case = create_test_case();

        let criteria = vec![EvaluationCriteria {
            name: "contains".to_string(),
            description: "Contains test".to_string(),
            weight: 1.0,
            evaluator_type: EvaluatorType::Contains,
        }];

        let result = service
            .evaluate(&test_case, "The answer is 4", &criteria)
            .await
            .unwrap();
        assert_eq!(result.overall_score, 1.0);
    }

    #[tokio::test]
    async fn test_compare() {
        let service = DefaultEvaluationService::new();
        let test_case = create_test_case();

        let criteria = vec![EvaluationCriteria {
            name: "exact".to_string(),
            description: "Exact match test".to_string(),
            weight: 1.0,
            evaluator_type: EvaluatorType::ExactMatch,
        }];

        let result = service.compare(&test_case, "4", "5", &criteria).await.unwrap();
        assert_eq!(result.winner, Some(Winner::ModelA));
    }
}
