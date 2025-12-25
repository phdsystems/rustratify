use std::sync::Arc;
use parking_lot::RwLock;
use crate::api::{analyzer::QualityAnalyzer, fixer::AutoFixer};
use crate::languages::Language;

pub struct AnalyzerRegistry {
    analyzers: RwLock<Vec<Arc<dyn QualityAnalyzer>>>,
}

impl AnalyzerRegistry {
    pub fn new() -> Self {
        Self { analyzers: RwLock::new(Vec::new()) }
    }

    pub fn register(&self, analyzer: Arc<dyn QualityAnalyzer>) {
        self.analyzers.write().push(analyzer);
    }

    pub fn get_for_language(&self, lang: Language) -> Vec<Arc<dyn QualityAnalyzer>> {
        self.analyzers.read()
            .iter()
            .filter(|a| a.supported_languages().contains(&lang))
            .cloned()
            .collect()
    }

    pub fn get_all(&self) -> Vec<Arc<dyn QualityAnalyzer>> {
        self.analyzers.read().clone()
    }
}

impl Default for AnalyzerRegistry {
    fn default() -> Self {
        Self::new()
    }
}

pub struct FixerRegistry {
    fixers: RwLock<Vec<Arc<dyn AutoFixer>>>,
}

impl FixerRegistry {
    pub fn new() -> Self {
        Self { fixers: RwLock::new(Vec::new()) }
    }

    pub fn register(&self, fixer: Arc<dyn AutoFixer>) {
        self.fixers.write().push(fixer);
    }

    pub fn get_for_violation(&self, violation: &crate::api::violation::Violation) -> Vec<Arc<dyn AutoFixer>> {
        let mut fixers: Vec<_> = self.fixers.read()
            .iter()
            .filter(|f| f.can_fix(violation))
            .cloned()
            .collect();
        fixers.sort_by_key(|f| -f.priority());
        fixers
    }
}

impl Default for FixerRegistry {
    fn default() -> Self {
        Self::new()
    }
}
