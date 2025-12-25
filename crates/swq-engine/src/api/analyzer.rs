use async_trait::async_trait;
use std::path::PathBuf;
use crate::languages::Language;
use super::violation::Violation;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnalyzerType {
    Linter,
    SecurityScanner,
    StyleChecker,
    ComplexityAnalyzer,
}

#[derive(Debug, Clone, Default)]
pub struct AnalyzerConfig {
    pub enabled_rules: Option<Vec<String>>,
    pub disabled_rules: Option<Vec<String>>,
    pub severity_overrides: std::collections::HashMap<String, super::violation::Severity>,
}

#[derive(Debug, Clone)]
pub struct AnalysisResult {
    pub violations: Vec<Violation>,
    pub files_analyzed: usize,
    pub duration_ms: u64,
}

#[async_trait]
pub trait QualityAnalyzer: Send + Sync {
    fn name(&self) -> &str;
    fn analyzer_type(&self) -> AnalyzerType;
    fn supported_languages(&self) -> &[Language];
    async fn analyze(&self, files: &[PathBuf], config: &AnalyzerConfig) -> Result<AnalysisResult, crate::SwqError>;
}
