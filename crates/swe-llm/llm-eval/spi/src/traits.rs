use crate::{EvalError, EvalResult};
use std::any::Any;
use std::fmt::Debug;

/// Service Provider Interface for evaluation providers
pub trait EvaluatorProvider: Send + Sync + Debug {
    /// Returns the name of the evaluator
    fn name(&self) -> &str;

    /// Evaluates the output against the expected value
    ///
    /// # Arguments
    /// * `output` - The actual output to evaluate
    /// * `expected` - The expected output (optional)
    /// * `context` - Additional context for evaluation (optional)
    ///
    /// # Returns
    /// A score between 0.0 and 1.0, where 1.0 is a perfect match
    fn evaluate(
        &self,
        output: &str,
        expected: Option<&str>,
        context: Option<&str>,
    ) -> EvalResult<f32>;

    /// Returns self as Any for downcasting
    fn as_any(&self) -> &dyn Any;
}
