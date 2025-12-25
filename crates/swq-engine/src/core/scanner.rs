use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use crate::api::{
    config::SwqConfig,
    analyzer::AnalyzerConfig,
    violation::Violation,
    fixer::FixResult,
};
use crate::languages::Language;
use crate::SwqError;
use super::orchestrator::QualityOrchestrator;

pub struct SwqScanner {
    config: SwqConfig,
    orchestrator: QualityOrchestrator,
}

impl SwqScanner {
    pub fn new(config: SwqConfig) -> Self {
        Self {
            config,
            orchestrator: QualityOrchestrator::new(),
        }
    }

    pub fn with_default_analyzers(config: SwqConfig) -> Self {
        let scanner = Self::new(config);
        // Register default analyzers here
        scanner
    }

    pub async fn scan_directory(&self, path: &Path) -> Result<Vec<Violation>, SwqError> {
        let files = self.collect_files(path)?;
        let analyzer_config = AnalyzerConfig::default();
        self.orchestrator.analyze_files(&files, &analyzer_config).await
    }

    pub async fn scan_files(&self, files: &[PathBuf]) -> Result<Vec<Violation>, SwqError> {
        let analyzer_config = AnalyzerConfig::default();
        self.orchestrator.analyze_files(files, &analyzer_config).await
    }

    pub async fn fix_all(&self, violations: &[Violation]) -> Vec<FixResult> {
        self.orchestrator.fix_violations(violations).await
    }

    fn collect_files(&self, path: &Path) -> Result<Vec<PathBuf>, SwqError> {
        let mut files = Vec::new();

        for entry in WalkDir::new(path)
            .into_iter()
            .filter_entry(|e| !self.is_excluded(e.path()))
        {
            let entry = entry.map_err(|e| SwqError::Io(e.into()))?;
            if entry.file_type().is_file() {
                if let Some(lang) = Language::detect(entry.path()) {
                    if self.config.languages.is_empty() || self.config.languages.contains(&lang) {
                        files.push(entry.path().to_path_buf());
                    }
                }
            }
        }

        Ok(files)
    }

    fn is_excluded(&self, path: &Path) -> bool {
        for pattern in &self.config.exclude_patterns {
            if path.to_string_lossy().contains(pattern) {
                return true;
            }
        }
        false
    }
}
