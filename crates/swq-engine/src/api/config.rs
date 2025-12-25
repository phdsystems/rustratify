use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use crate::languages::Language;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwqConfig {
    pub languages: Vec<Language>,
    pub rules_path: Option<PathBuf>,
    pub exclude_patterns: Vec<String>,
    pub include_patterns: Vec<String>,
    pub severity_threshold: Option<super::violation::Severity>,
    pub auto_fix: bool,
}

impl Default for SwqConfig {
    fn default() -> Self {
        Self {
            languages: vec![],
            rules_path: None,
            exclude_patterns: vec!["node_modules".into(), "target".into(), ".git".into()],
            include_patterns: vec![],
            severity_threshold: None,
            auto_fix: false,
        }
    }
}
