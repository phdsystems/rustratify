//! YAML rule loader matching Java RuleLoader pattern

use std::path::Path;
use std::collections::HashMap;
use crate::api::error::SwqError;
use super::definition::{RuleDefinition, RulesFile};

/// Loader for YAML rule definitions
/// Matches Java RuleLoader class
pub struct RuleLoader {
    rules: HashMap<String, RuleDefinition>,
}

impl RuleLoader {
    /// Create a new empty rule loader
    pub fn new() -> Self {
        Self { rules: HashMap::new() }
    }

    /// Load rules from a YAML file
    pub fn load_from_file(&mut self, path: &Path) -> Result<usize, SwqError> {
        let content = std::fs::read_to_string(path)
            .map_err(SwqError::Io)?;

        // Parse the YAML file with 'rules:' wrapper
        let rules_file: RulesFile = serde_yaml::from_str(&content)
            .map_err(|e| SwqError::Parse(format!("Failed to parse {}: {}", path.display(), e)))?;

        let count = rules_file.rules.len();

        // Add ID to each rule from the map key
        for (id, mut rule) in rules_file.rules {
            rule.id = id.clone();
            self.rules.insert(id, rule);
        }

        Ok(count)
    }

    /// Load rules from a directory (all .yaml/.yml files)
    pub fn load_from_directory(&mut self, dir: &Path) -> Result<usize, SwqError> {
        let mut total = 0;

        if !dir.is_dir() {
            return Ok(0);
        }

        for entry in std::fs::read_dir(dir).map_err(SwqError::Io)? {
            let entry = entry.map_err(SwqError::Io)?;
            let path = entry.path();

            if path.extension().map_or(false, |e| e == "yaml" || e == "yml") {
                match self.load_from_file(&path) {
                    Ok(count) => total += count,
                    Err(e) => tracing::warn!("Failed to load {}: {}", path.display(), e),
                }
            }
        }

        Ok(total)
    }

    /// Get a rule by ID
    pub fn get_rule(&self, id: &str) -> Option<&RuleDefinition> {
        self.rules.get(id)
    }

    /// Get all rules
    pub fn get_all_rules(&self) -> Vec<&RuleDefinition> {
        self.rules.values().collect()
    }

    /// Get rules for a specific language (by ID prefix)
    pub fn get_rules_for_language(&self, lang: crate::languages::Language) -> Vec<&RuleDefinition> {
        let prefix = match lang {
            crate::languages::Language::Rust => "RS-",
            crate::languages::Language::TypeScript | crate::languages::Language::JavaScript => "TS-",
            crate::languages::Language::Python => "PY-",
            crate::languages::Language::Java => "JV-",
            crate::languages::Language::Go => "GO-",
            crate::languages::Language::Cpp | crate::languages::Language::C => "CPP-",
        };

        self.rules.values()
            .filter(|r| r.id.starts_with(prefix))
            .collect()
    }

    /// Get enabled rules only
    pub fn get_enabled_rules(&self) -> Vec<&RuleDefinition> {
        self.rules.values()
            .filter(|r| r.enabled)
            .collect()
    }

    /// Get rule count
    pub fn count(&self) -> usize {
        self.rules.len()
    }
}

impl Default for RuleLoader {
    fn default() -> Self {
        Self::new()
    }
}
