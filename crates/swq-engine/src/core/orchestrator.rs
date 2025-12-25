use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Semaphore;
use futures::future::join_all;
use crate::api::{
    analyzer::{AnalyzerConfig, QualityAnalyzer},
    violation::Violation,
    fixer::{AutoFixer, FixResult},
};
use crate::analyzers::{ClippyAnalyzer, EslintAnalyzer, CoverageAnalyzer};
use crate::SwqError;
use super::registry::{AnalyzerRegistry, FixerRegistry};

pub struct QualityOrchestrator {
    analyzer_registry: Arc<AnalyzerRegistry>,
    fixer_registry: Arc<FixerRegistry>,
    max_concurrent: usize,
}

impl QualityOrchestrator {
    pub fn new() -> Self {
        Self {
            analyzer_registry: Arc::new(AnalyzerRegistry::new()),
            fixer_registry: Arc::new(FixerRegistry::new()),
            max_concurrent: 4,
        }
    }

    /// Create orchestrator with default tool wrappers (Clippy, ESLint, Coverage)
    ///
    /// Like Java swq-engine: wraps existing tools instead of reimplementing rules.
    pub fn with_default_analyzers() -> Self {
        let orchestrator = Self::new();

        // Register tool wrappers - like Java wrapping Checkstyle/PMD/SpotBugs
        orchestrator.register_analyzer(Arc::new(ClippyAnalyzer::new()));
        orchestrator.register_analyzer(Arc::new(EslintAnalyzer::new()));
        orchestrator.register_analyzer(Arc::new(CoverageAnalyzer::new()));

        orchestrator
    }

    pub fn register_analyzer(&self, analyzer: Arc<dyn QualityAnalyzer>) {
        self.analyzer_registry.register(analyzer);
    }

    pub fn register_fixer(&self, fixer: Arc<dyn AutoFixer>) {
        self.fixer_registry.register(fixer);
    }

    pub async fn analyze_files(&self, files: &[PathBuf], config: &AnalyzerConfig) -> Result<Vec<Violation>, SwqError> {
        let semaphore = Arc::new(Semaphore::new(self.max_concurrent));
        let analyzers = self.analyzer_registry.get_all();

        let mut tasks = Vec::new();
        for analyzer in analyzers {
            let files = files.to_vec();
            let config = config.clone();
            let sem = semaphore.clone();

            tasks.push(tokio::spawn(async move {
                let _permit = sem.acquire().await.unwrap();
                analyzer.analyze(&files, &config).await
            }));
        }

        let results = join_all(tasks).await;
        let mut all_violations = Vec::new();

        for result in results {
            match result {
                Ok(Ok(analysis)) => all_violations.extend(analysis.violations),
                Ok(Err(e)) => tracing::warn!("Analysis error: {}", e),
                Err(e) => tracing::warn!("Task error: {}", e),
            }
        }

        Ok(all_violations)
    }

    pub async fn fix_violations(&self, violations: &[Violation]) -> Vec<FixResult> {
        let mut results = Vec::new();

        for violation in violations {
            let fixers = self.fixer_registry.get_for_violation(violation);
            if let Some(fixer) = fixers.first() {
                results.push(fixer.fix(violation).await);
            }
        }

        results
    }
}

impl Default for QualityOrchestrator {
    fn default() -> Self {
        Self::new()
    }
}
