//! SWQ - Software Quality wrapper crate
//!
//! Re-exports from swq-engine with additional convenience types

use serde::{Deserialize, Serialize};

// Re-export core types from swq-engine
pub use swq_engine::{SwqScanner, Violation, Severity};

/// Quality report summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityReport {
    pub total_files: usize,
    pub total_violations: usize,
    pub violations_by_severity: ViolationsBySeverity,
    pub violations: Vec<Violation>,
    pub coverage: Option<CoverageReport>,
    pub analysis_time_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ViolationsBySeverity {
    pub critical: usize,
    pub error: usize,
    pub warning: usize,
    pub info: usize,
    pub hint: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverageReport {
    pub line_coverage: f64,
    pub branch_coverage: f64,
    pub function_coverage: f64,
    pub covered_lines: usize,
    pub total_lines: usize,
}

impl QualityReport {
    pub fn new() -> Self {
        Self {
            total_files: 0,
            total_violations: 0,
            violations_by_severity: ViolationsBySeverity::default(),
            violations: Vec::new(),
            coverage: None,
            analysis_time_ms: 0,
        }
    }

    pub fn from_violations(violations: Vec<Violation>) -> Self {
        let mut report = Self::new();
        report.total_violations = violations.len();

        for v in &violations {
            match v.severity {
                Severity::Critical => report.violations_by_severity.critical += 1,
                Severity::Error => report.violations_by_severity.error += 1,
                Severity::Warning => report.violations_by_severity.warning += 1,
                Severity::Info => report.violations_by_severity.info += 1,
                Severity::Hint => report.violations_by_severity.hint += 1,
            }
        }

        report.violations = violations;
        report
    }
}

impl Default for QualityReport {
    fn default() -> Self {
        Self::new()
    }
}
