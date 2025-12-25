use llm_eval_common::{EvalError, EvalResult};
use llm_eval_spi::EvaluatorProvider;
use std::any::Any;

/// Evaluator that checks if the expected string is contained in the output
#[derive(Debug, Clone)]
pub struct ContainsEvaluator {
    case_sensitive: bool,
}

impl ContainsEvaluator {
    pub fn new() -> Self {
        Self {
            case_sensitive: true,
        }
    }

    pub fn with_case_sensitivity(case_sensitive: bool) -> Self {
        Self { case_sensitive }
    }
}

impl Default for ContainsEvaluator {
    fn default() -> Self {
        Self::new()
    }
}

impl EvaluatorProvider for ContainsEvaluator {
    fn name(&self) -> &str {
        "contains"
    }

    fn evaluate(
        &self,
        output: &str,
        expected: Option<&str>,
        _context: Option<&str>,
    ) -> EvalResult<f32> {
        let expected = expected.ok_or_else(|| {
            EvalError::InvalidTestCase("Expected output is required for contains check".to_string())
        })?;

        let contains = if self.case_sensitive {
            output.contains(expected)
        } else {
            output.to_lowercase().contains(&expected.to_lowercase())
        };

        Ok(if contains { 1.0 } else { 0.0 })
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_contains_success() {
        let evaluator = ContainsEvaluator::new();
        let score = evaluator
            .evaluate("hello world", Some("world"), None)
            .unwrap();
        assert_eq!(score, 1.0);
    }

    #[test]
    fn test_contains_failure() {
        let evaluator = ContainsEvaluator::new();
        let score = evaluator
            .evaluate("hello world", Some("foo"), None)
            .unwrap();
        assert_eq!(score, 0.0);
    }

    #[test]
    fn test_case_insensitive() {
        let evaluator = ContainsEvaluator::with_case_sensitivity(false);
        let score = evaluator
            .evaluate("Hello World", Some("WORLD"), None)
            .unwrap();
        assert_eq!(score, 1.0);
    }
}
