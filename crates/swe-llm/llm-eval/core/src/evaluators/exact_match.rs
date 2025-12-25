use llm_eval_common::{EvalError, EvalResult};
use llm_eval_spi::EvaluatorProvider;
use std::any::Any;

/// Evaluator that checks for exact string matches
#[derive(Debug, Clone)]
pub struct ExactMatchEvaluator {
    case_sensitive: bool,
}

impl ExactMatchEvaluator {
    pub fn new() -> Self {
        Self {
            case_sensitive: true,
        }
    }

    pub fn with_case_sensitivity(case_sensitive: bool) -> Self {
        Self { case_sensitive }
    }
}

impl Default for ExactMatchEvaluator {
    fn default() -> Self {
        Self::new()
    }
}

impl EvaluatorProvider for ExactMatchEvaluator {
    fn name(&self) -> &str {
        "exact_match"
    }

    fn evaluate(
        &self,
        output: &str,
        expected: Option<&str>,
        _context: Option<&str>,
    ) -> EvalResult<f32> {
        let expected = expected.ok_or_else(|| {
            EvalError::InvalidTestCase("Expected output is required for exact match".to_string())
        })?;

        let matches = if self.case_sensitive {
            output == expected
        } else {
            output.to_lowercase() == expected.to_lowercase()
        };

        Ok(if matches { 1.0 } else { 0.0 })
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exact_match_success() {
        let evaluator = ExactMatchEvaluator::new();
        let score = evaluator
            .evaluate("hello world", Some("hello world"), None)
            .unwrap();
        assert_eq!(score, 1.0);
    }

    #[test]
    fn test_exact_match_failure() {
        let evaluator = ExactMatchEvaluator::new();
        let score = evaluator
            .evaluate("hello world", Some("hello"), None)
            .unwrap();
        assert_eq!(score, 0.0);
    }

    #[test]
    fn test_case_insensitive() {
        let evaluator = ExactMatchEvaluator::with_case_sensitivity(false);
        let score = evaluator
            .evaluate("Hello World", Some("hello world"), None)
            .unwrap();
        assert_eq!(score, 1.0);
    }
}
