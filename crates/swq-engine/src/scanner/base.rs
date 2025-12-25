//! Abstract base scanner - loads metadata from YAML
//!
//! Matches Java AbstractQualityRule pattern

use std::sync::Arc;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::path::Path;

use super::{Scanner, Violation, Severity, Category};
use crate::rules::{RuleDefinition, RuleLoader};

/// Static rule loader - loaded once at startup
static RULE_CACHE: Lazy<RwLock<HashMap<String, Arc<RuleDefinition>>>> =
    Lazy::new(|| RwLock::new(HashMap::new()));

/// Load rules from a YAML file into the cache
pub fn load_rules_from_file(path: &Path) -> Result<usize, crate::SwqError> {
    let mut loader = RuleLoader::new();
    let count = loader.load_from_file(path)?;

    let mut cache = RULE_CACHE.write();
    for rule in loader.get_all_rules() {
        cache.insert(rule.id.clone(), Arc::new(rule.clone()));
    }

    Ok(count)
}

/// Load rules from a directory
pub fn load_rules_from_directory(dir: &Path) -> Result<usize, crate::SwqError> {
    let mut loader = RuleLoader::new();
    let count = loader.load_from_directory(dir)?;

    let mut cache = RULE_CACHE.write();
    for rule in loader.get_all_rules() {
        cache.insert(rule.id.clone(), Arc::new(rule.clone()));
    }

    Ok(count)
}

/// Get a rule definition by ID
pub fn get_rule(scanner_id: &str) -> Option<Arc<RuleDefinition>> {
    RULE_CACHE.read().get(scanner_id).cloned()
}

/// Abstract scanner base - provides common functionality
/// Concrete scanners should embed this and delegate metadata methods
pub struct AbstractScanner {
    pub scanner_id: String,
    pub rule: Arc<RuleDefinition>,
}

impl AbstractScanner {
    /// Create from scanner ID - loads metadata from YAML cache
    pub fn new(scanner_id: &str) -> Result<Self, crate::SwqError> {
        let rule = get_rule(scanner_id).ok_or_else(|| {
            crate::SwqError::RuleNotFound(format!(
                "Rule {} not found in YAML. Did you load the rules file?",
                scanner_id
            ))
        })?;

        Ok(Self {
            scanner_id: scanner_id.to_string(),
            rule,
        })
    }

    /// Get scanner ID
    pub fn scanner_id(&self) -> &str {
        &self.scanner_id
    }

    /// Get name from YAML
    pub fn name(&self) -> &str {
        &self.rule.name
    }

    /// Get description from YAML
    pub fn description(&self) -> &str {
        &self.rule.description
    }

    /// Get severity from YAML
    pub fn severity(&self) -> Severity {
        match self.rule.severity {
            crate::api::violation::Severity::Critical => Severity::Critical,
            crate::api::violation::Severity::Error => Severity::Error,
            crate::api::violation::Severity::Warning => Severity::Warning,
            crate::api::violation::Severity::Info => Severity::Info,
            crate::api::violation::Severity::Hint => Severity::Info,
        }
    }

    /// Get category from YAML
    pub fn category(&self) -> Category {
        match self.rule.category {
            crate::rules::RuleCategory::Quality => Category::Quality,
            crate::rules::RuleCategory::Security => Category::Security,
            crate::rules::RuleCategory::Dependencies => Category::Dependencies,
            crate::rules::RuleCategory::Structure => Category::Structure,
            crate::rules::RuleCategory::Style => Category::Style,
            crate::rules::RuleCategory::Testing => Category::Testing,
            crate::rules::RuleCategory::Performance => Category::Performance,
            crate::rules::RuleCategory::Naming => Category::Naming,
        }
    }

    /// Check if enabled
    pub fn is_enabled(&self) -> bool {
        self.rule.enabled
    }

    /// Get fix suggestion
    pub fn fix(&self) -> Option<&str> {
        if self.rule.fix.is_empty() {
            None
        } else {
            Some(&self.rule.fix)
        }
    }

    /// Create a violation with metadata from YAML
    pub fn create_violation(&self, target: &str, message: &str) -> Violation {
        let mut violation = Violation::new(
            &self.scanner_id,
            self.name(),
            target,
            message,
            self.severity(),
            self.category(),
        );

        if let Some(fix) = self.fix() {
            violation = violation.with_fix(fix);
        }

        violation
    }
}
