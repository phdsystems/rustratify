use async_trait::async_trait;
use llm_eval_common::{ComparisonResult, EvalResult, EvaluationCriteria, EvaluationResult, TestCase};

/// API trait for evaluation services
#[async_trait]
pub trait EvaluationService: Send + Sync {
    /// Evaluates a test case output against criteria
    ///
    /// # Arguments
    /// * `test_case` - The test case being evaluated
    /// * `output` - The actual output from the model
    /// * `criteria` - The evaluation criteria to apply
    ///
    /// # Returns
    /// An evaluation result with scores for each criterion
    async fn evaluate(
        &self,
        test_case: &TestCase,
        output: &str,
        criteria: &[EvaluationCriteria],
    ) -> EvalResult<EvaluationResult>;

    /// Compares two model outputs for the same test case
    ///
    /// # Arguments
    /// * `test_case` - The test case being evaluated
    /// * `output_a` - Output from model A
    /// * `output_b` - Output from model B
    /// * `criteria` - The evaluation criteria to apply
    ///
    /// # Returns
    /// A comparison result indicating which model performed better
    async fn compare(
        &self,
        test_case: &TestCase,
        output_a: &str,
        output_b: &str,
        criteria: &[EvaluationCriteria],
    ) -> EvalResult<ComparisonResult>;
}
