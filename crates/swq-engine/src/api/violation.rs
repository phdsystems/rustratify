//! Violation model - output from analyzers and scanners
//!
//! Matches Java Violation class with all metadata

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Severity levels matching Java enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Severity {
    Critical,
    Error,
    Warning,
    Info,
    Hint,
}

/// Category of violation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Category {
    Quality,
    Security,
    Dependencies,
    Structure,
    Style,
    Testing,
    Performance,
    Naming,
}

/// Violation output from an analyzer or scanner
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Violation {
    /// Rule/Scanner ID (CQ-001, RS-001, no-console, clippy::unwrap, etc.)
    pub rule_id: String,

    /// Rule/Scanner name
    pub rule_name: String,

    /// Target that was scanned (file path, module name, etc.)
    pub target: String,

    /// Specific violation message
    pub message: String,

    /// Severity level
    pub severity: Severity,

    /// Category
    pub category: Category,

    /// Fix suggestion
    pub suggested_fix: Option<String>,

    /// Reference documentation
    pub reference: Option<String>,

    /// Location in source code
    pub location: Option<ViolationLocation>,
}

/// Location of a violation in source code
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViolationLocation {
    pub file_path: PathBuf,
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub end_line: Option<usize>,
    pub end_column: Option<usize>,
}

impl Violation {
    /// Create a new violation with required fields
    pub fn new(
        rule_id: impl Into<String>,
        rule_name: impl Into<String>,
        target: impl Into<String>,
        message: impl Into<String>,
        severity: Severity,
        category: Category,
    ) -> Self {
        Self {
            rule_id: rule_id.into(),
            rule_name: rule_name.into(),
            target: target.into(),
            message: message.into(),
            severity,
            category,
            suggested_fix: None,
            reference: None,
            location: None,
        }
    }

    /// Add fix suggestion
    pub fn with_fix(mut self, fix: impl Into<String>) -> Self {
        self.suggested_fix = Some(fix.into());
        self
    }

    /// Add reference
    pub fn with_reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }

    /// Add location
    pub fn with_location(mut self, location: ViolationLocation) -> Self {
        self.location = Some(location);
        self
    }

    /// Add file location
    pub fn at_file(mut self, file_path: PathBuf, line: usize, column: usize) -> Self {
        self.location = Some(ViolationLocation {
            file_path,
            line: Some(line),
            column: Some(column),
            end_line: None,
            end_column: None,
        });
        self
    }
}
