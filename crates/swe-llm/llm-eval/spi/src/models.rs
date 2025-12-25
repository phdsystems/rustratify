use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestCase {
    pub id: String,
    pub input: String,
    pub expected_output: Option<String>,
    pub context: Option<String>,
    pub metadata: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationCriteria {
    pub name: String,
    pub description: String,
    pub weight: f32,
    pub evaluator_type: EvaluatorType,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum EvaluatorType {
    ExactMatch,
    Contains,
    Bleu,
    Rouge,
    SemanticSimilarity,
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationResult {
    pub test_case_id: String,
    pub output: String,
    pub expected: Option<String>,
    pub scores: Vec<MetricScore>,
    pub overall_score: f32,
    pub latency_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricScore {
    pub metric: String,
    pub score: f32,
    pub weight: f32,
    pub details: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonResult {
    pub test_case_id: String,
    pub model_a: String,
    pub model_b: String,
    pub winner: Option<Winner>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Winner {
    ModelA,
    ModelB,
    Tie,
}
