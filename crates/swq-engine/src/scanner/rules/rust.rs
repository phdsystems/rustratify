//! Rust code quality rules
//!
//! Follows Java pattern: YAML for metadata, code for detection logic

use async_trait::async_trait;
use std::path::PathBuf;

use crate::scanner::{Scanner, ScannerProvider, Violation, Severity, Category};
use crate::scanner::base::AbstractScanner;
use crate::languages::rust::parser::RustParser;

/// Target for Rust scanners - a source file
pub struct RustSourceFile {
    pub path: PathBuf,
    pub content: String,
}

// ============================================================================
// RS-001: No unwrap() in library code
// ============================================================================

pub struct RS001NoUnwrap {
    base: AbstractScanner,
}

impl RS001NoUnwrap {
    pub fn new() -> Result<Self, crate::SwqError> {
        Ok(Self {
            base: AbstractScanner::new("RS-001")?,
        })
    }
}

#[async_trait]
impl Scanner<RustSourceFile> for RS001NoUnwrap {
    fn scanner_id(&self) -> &str { self.base.scanner_id() }
    fn name(&self) -> &str { self.base.name() }
    fn description(&self) -> &str { self.base.description() }
    fn category(&self) -> Category { self.base.category() }
    fn severity(&self) -> Severity { self.base.severity() }
    fn is_enabled(&self) -> bool { self.base.is_enabled() }

    async fn scan(&self, target: &RustSourceFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        // Skip main.rs and bin files
        let path_str = target.path.to_string_lossy();
        if path_str.ends_with("main.rs") || path_str.contains("/bin/") {
            return violations;
        }

        // Parse with tree-sitter
        let mut parser = match RustParser::new() {
            Ok(p) => p,
            Err(_) => return violations,
        };

        let tree = match parser.parse(&target.content) {
            Ok(t) => t,
            Err(_) => return violations,
        };

        // Find .unwrap() calls
        let call_nodes = parser.find_nodes(&tree, &target.content, "call_expression");
        for node_info in call_nodes {
            if node_info.text.ends_with(".unwrap()") {
                let mut v = self.base.create_violation(
                    &target.path.to_string_lossy(),
                    &format!("Found .unwrap() call: {}", node_info.text.chars().take(50).collect::<String>()),
                );
                v = v.at_file(
                    target.path.clone(),
                    node_info.node.start_position().row + 1,
                    node_info.node.start_position().column + 1,
                );
                violations.push(v);
            }
        }

        violations
    }
}

// ============================================================================
// RS-003: No println! in library code
// ============================================================================

pub struct RS003NoPrintln {
    base: AbstractScanner,
}

impl RS003NoPrintln {
    pub fn new() -> Result<Self, crate::SwqError> {
        Ok(Self {
            base: AbstractScanner::new("RS-003")?,
        })
    }
}

#[async_trait]
impl Scanner<RustSourceFile> for RS003NoPrintln {
    fn scanner_id(&self) -> &str { self.base.scanner_id() }
    fn name(&self) -> &str { self.base.name() }
    fn description(&self) -> &str { self.base.description() }
    fn category(&self) -> Category { self.base.category() }
    fn severity(&self) -> Severity { self.base.severity() }
    fn is_enabled(&self) -> bool { self.base.is_enabled() }

    async fn scan(&self, target: &RustSourceFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        // Skip main.rs and bin files
        let path_str = target.path.to_string_lossy();
        if path_str.ends_with("main.rs") || path_str.contains("/bin/") {
            return violations;
        }

        let mut parser = match RustParser::new() {
            Ok(p) => p,
            Err(_) => return violations,
        };

        let tree = match parser.parse(&target.content) {
            Ok(t) => t,
            Err(_) => return violations,
        };

        // Find println! macros
        let macro_nodes = parser.find_nodes(&tree, &target.content, "macro_invocation");
        for node_info in macro_nodes {
            if node_info.text.starts_with("println!") {
                let mut v = self.base.create_violation(
                    &target.path.to_string_lossy(),
                    "Found println! in library code",
                );
                v = v.at_file(
                    target.path.clone(),
                    node_info.node.start_position().row + 1,
                    node_info.node.start_position().column + 1,
                );
                violations.push(v);
            }
        }

        violations
    }
}

// ============================================================================
// RS-005: No dbg! macro
// ============================================================================

pub struct RS005NoDbg {
    base: AbstractScanner,
}

impl RS005NoDbg {
    pub fn new() -> Result<Self, crate::SwqError> {
        Ok(Self {
            base: AbstractScanner::new("RS-005")?,
        })
    }
}

#[async_trait]
impl Scanner<RustSourceFile> for RS005NoDbg {
    fn scanner_id(&self) -> &str { self.base.scanner_id() }
    fn name(&self) -> &str { self.base.name() }
    fn description(&self) -> &str { self.base.description() }
    fn category(&self) -> Category { self.base.category() }
    fn severity(&self) -> Severity { self.base.severity() }
    fn is_enabled(&self) -> bool { self.base.is_enabled() }

    async fn scan(&self, target: &RustSourceFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        let mut parser = match RustParser::new() {
            Ok(p) => p,
            Err(_) => return violations,
        };

        let tree = match parser.parse(&target.content) {
            Ok(t) => t,
            Err(_) => return violations,
        };

        let macro_nodes = parser.find_nodes(&tree, &target.content, "macro_invocation");
        for node_info in macro_nodes {
            if node_info.text.starts_with("dbg!") {
                let mut v = self.base.create_violation(
                    &target.path.to_string_lossy(),
                    "Found dbg! macro - remove before committing",
                );
                v = v.at_file(
                    target.path.clone(),
                    node_info.node.start_position().row + 1,
                    node_info.node.start_position().column + 1,
                );
                violations.push(v);
            }
        }

        violations
    }
}

// ============================================================================
// Rust Rule Provider - aggregates all Rust rules
// ============================================================================

pub struct RustRuleProvider {
    scanners: Vec<Box<dyn Scanner<RustSourceFile>>>,
}

impl RustRuleProvider {
    pub fn new() -> Result<Self, crate::SwqError> {
        // Load rules from YAML first
        let config_path = std::path::Path::new("config/rust/code-quality-rules.yaml");
        if config_path.exists() {
            crate::scanner::base::load_rules_from_file(config_path)?;
        }

        // Create scanner instances
        let scanners: Vec<Box<dyn Scanner<RustSourceFile>>> = vec![
            Box::new(RS001NoUnwrap::new()?),
            Box::new(RS003NoPrintln::new()?),
            Box::new(RS005NoDbg::new()?),
            // Add more rules here...
        ];

        Ok(Self { scanners })
    }
}

impl ScannerProvider<RustSourceFile> for RustRuleProvider {
    fn scanners(&self) -> Vec<Box<dyn Scanner<RustSourceFile>>> {
        // Return clones - this is a limitation, may need Arc
        vec![] // TODO: Fix lifetime issue
    }

    fn provider_id(&self) -> &str {
        "rust-quality-rules"
    }

    fn name(&self) -> &str {
        "Rust Code Quality Rules"
    }

    fn priority(&self) -> i32 {
        70
    }
}
