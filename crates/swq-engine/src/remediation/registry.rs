//! Fixer registry for managing auto-fix implementations

use std::sync::Arc;
use parking_lot::RwLock;
use crate::api::fixer::{AutoFixer, FixResult, FileDiff};
use crate::api::violation::Violation;

/// Registry for managing available fixers
pub struct FixerRegistry {
    fixers: RwLock<Vec<Arc<dyn AutoFixer>>>,
}

impl FixerRegistry {
    /// Create a new empty fixer registry
    pub fn new() -> Self {
        Self {
            fixers: RwLock::new(Vec::new()),
        }
    }

    /// Register a new fixer
    pub fn register(&self, fixer: Arc<dyn AutoFixer>) {
        self.fixers.write().push(fixer);
    }

    /// Register multiple fixers at once
    pub fn register_many(&self, fixers: Vec<Arc<dyn AutoFixer>>) {
        let mut registry = self.fixers.write();
        for fixer in fixers {
            registry.push(fixer);
        }
    }

    /// Get all fixers that can handle a specific violation
    pub fn get_for_violation(&self, violation: &Violation) -> Vec<Arc<dyn AutoFixer>> {
        let mut fixers: Vec<_> = self
            .fixers
            .read()
            .iter()
            .filter(|f| f.can_fix(violation))
            .cloned()
            .collect();

        // Sort by priority (highest first)
        fixers.sort_by_key(|f| std::cmp::Reverse(f.priority()));
        fixers
    }

    /// Get the best fixer for a violation (highest priority)
    pub fn get_best_fixer(&self, violation: &Violation) -> Option<Arc<dyn AutoFixer>> {
        self.get_for_violation(violation).into_iter().next()
    }

    /// Get all registered fixers
    pub fn get_all(&self) -> Vec<Arc<dyn AutoFixer>> {
        self.fixers.read().clone()
    }

    /// Get fixer by name
    pub fn get_by_name(&self, name: &str) -> Option<Arc<dyn AutoFixer>> {
        self.fixers
            .read()
            .iter()
            .find(|f| f.name() == name)
            .cloned()
    }

    /// Check if a violation has any available fixers
    pub fn has_fixer_for(&self, violation: &Violation) -> bool {
        self.fixers.read().iter().any(|f| f.can_fix(violation))
    }

    /// Get number of registered fixers
    pub fn count(&self) -> usize {
        self.fixers.read().len()
    }

    /// Clear all registered fixers
    pub fn clear(&self) {
        self.fixers.write().clear();
    }
}

impl Default for FixerRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Batch fixer that applies multiple fixes in sequence
pub struct BatchFixer {
    registry: Arc<FixerRegistry>,
}

impl BatchFixer {
    /// Create a new batch fixer with a registry
    pub fn new(registry: Arc<FixerRegistry>) -> Self {
        Self { registry }
    }

    /// Preview fixes for multiple violations
    pub async fn preview_all(&self, violations: &[Violation]) -> Vec<(Violation, Option<FileDiff>)> {
        let mut results = Vec::new();

        for violation in violations {
            let preview = if let Some(fixer) = self.registry.get_best_fixer(violation) {
                fixer.preview_fix(violation).await
            } else {
                None
            };
            results.push((violation.clone(), preview));
        }

        results
    }

    /// Apply fixes for multiple violations
    pub async fn fix_all(&self, violations: &[Violation]) -> Vec<FixResult> {
        let mut results = Vec::new();

        for violation in violations {
            if let Some(fixer) = self.registry.get_best_fixer(violation) {
                results.push(fixer.fix(violation).await);
            } else {
                results.push(FixResult {
                    success: false,
                    violation: violation.clone(),
                    applied_fix: None,
                    error: Some("No fixer available for this violation".to_string()),
                });
            }
        }

        results
    }

    /// Apply fixes only for specific rule IDs
    pub async fn fix_by_rules(
        &self,
        violations: &[Violation],
        rule_ids: &[String],
    ) -> Vec<FixResult> {
        let filtered: Vec<_> = violations
            .iter()
            .filter(|v| rule_ids.contains(&v.rule_id))
            .cloned()
            .collect();

        self.fix_all(&filtered).await
    }

    /// Get fix statistics for a set of violations
    pub fn get_fix_stats(&self, violations: &[Violation]) -> FixStats {
        let mut fixable = 0;
        let mut unfixable = 0;
        let mut by_rule: std::collections::HashMap<String, (usize, usize)> =
            std::collections::HashMap::new();

        for violation in violations {
            let has_fixer = self.registry.has_fixer_for(violation);
            if has_fixer {
                fixable += 1;
            } else {
                unfixable += 1;
            }

            let entry = by_rule.entry(violation.rule_id.clone()).or_insert((0, 0));
            if has_fixer {
                entry.0 += 1;
            } else {
                entry.1 += 1;
            }
        }

        FixStats {
            total: violations.len(),
            fixable,
            unfixable,
            by_rule,
        }
    }
}

/// Statistics about fixable violations
#[derive(Debug, Clone)]
pub struct FixStats {
    pub total: usize,
    pub fixable: usize,
    pub unfixable: usize,
    pub by_rule: std::collections::HashMap<String, (usize, usize)>, // (fixable, unfixable)
}

impl FixStats {
    /// Get percentage of violations that are fixable
    pub fn fixable_percentage(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            (self.fixable as f64 / self.total as f64) * 100.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use crate::api::violation::{Severity, Category};

    struct MockFixer {
        name: String,
        priority: i32,
        rule_id: String,
    }

    #[async_trait]
    impl AutoFixer for MockFixer {
        fn name(&self) -> &str {
            &self.name
        }

        fn priority(&self) -> i32 {
            self.priority
        }

        fn can_fix(&self, violation: &Violation) -> bool {
            violation.rule_id == self.rule_id
        }

        async fn fix(&self, violation: &Violation) -> FixResult {
            FixResult {
                success: true,
                violation: violation.clone(),
                applied_fix: Some("mock fix".to_string()),
                error: None,
            }
        }

        async fn preview_fix(&self, _violation: &Violation) -> Option<FileDiff> {
            None
        }
    }

    #[test]
    fn test_registry_priority() {
        let registry = FixerRegistry::new();

        registry.register(Arc::new(MockFixer {
            name: "low".to_string(),
            priority: 10,
            rule_id: "R001".to_string(),
        }));

        registry.register(Arc::new(MockFixer {
            name: "high".to_string(),
            priority: 100,
            rule_id: "R001".to_string(),
        }));

        let violation = Violation::new(
            "R001",
            "Test Rule",
            "/test.rs",
            "test",
            Severity::Warning,
            Category::Quality,
        );

        let best = registry.get_best_fixer(&violation).unwrap();
        assert_eq!(best.name(), "high");
    }
}
