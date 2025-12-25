use thiserror::Error;

#[derive(Error, Debug)]
pub enum EvalError {
    #[error("Invalid test case: {0}")]
    InvalidTestCase(String),

    #[error("Evaluator not found: {0}")]
    EvaluatorNotFound(String),

    #[error("Evaluation failed: {0}")]
    EvaluationFailed(String),

    #[error("Invalid criteria: {0}")]
    InvalidCriteria(String),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("{0}")]
    Other(String),
}
