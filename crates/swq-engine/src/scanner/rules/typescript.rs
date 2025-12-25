//! TypeScript code quality rules
//!
//! Follows Java pattern: YAML for metadata, code for detection logic

use async_trait::async_trait;
use std::path::PathBuf;

use crate::scanner::{Scanner, ScannerProvider, Violation, Severity, Category};
use crate::scanner::base::AbstractScanner;
use crate::languages::typescript::parser::TypeScriptParser;

/// Target for TypeScript scanners - a source file
pub struct TypeScriptSourceFile {
    pub path: PathBuf,
    pub content: String,
}

// ============================================================================
// TS-001: No console.log
// ============================================================================

pub struct TS001NoConsoleLog {
    base: AbstractScanner,
}

impl TS001NoConsoleLog {
    pub fn new() -> Result<Self, crate::SwqError> {
        Ok(Self {
            base: AbstractScanner::new("TS-001")?,
        })
    }
}

#[async_trait]
impl Scanner<TypeScriptSourceFile> for TS001NoConsoleLog {
    fn scanner_id(&self) -> &str { self.base.scanner_id() }
    fn name(&self) -> &str { self.base.name() }
    fn description(&self) -> &str { self.base.description() }
    fn category(&self) -> Category { self.base.category() }
    fn severity(&self) -> Severity { self.base.severity() }
    fn is_enabled(&self) -> bool { self.base.is_enabled() }

    async fn scan(&self, target: &TypeScriptSourceFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        let mut parser = match TypeScriptParser::new() {
            Ok(p) => p,
            Err(_) => return violations,
        };

        let tree = match parser.parse(&target.content) {
            Ok(t) => t,
            Err(_) => return violations,
        };

        // Find console.log calls
        let call_nodes = parser.find_nodes(&tree, &target.content, "call_expression");
        for node_info in call_nodes {
            if node_info.text.starts_with("console.log") {
                let mut v = self.base.create_violation(
                    &target.path.to_string_lossy(),
                    "Found console.log - use proper logging",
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
// TS-002: No 'any' type
// ============================================================================

pub struct TS002NoAny {
    base: AbstractScanner,
}

impl TS002NoAny {
    pub fn new() -> Result<Self, crate::SwqError> {
        Ok(Self {
            base: AbstractScanner::new("TS-002")?,
        })
    }
}

#[async_trait]
impl Scanner<TypeScriptSourceFile> for TS002NoAny {
    fn scanner_id(&self) -> &str { self.base.scanner_id() }
    fn name(&self) -> &str { self.base.name() }
    fn description(&self) -> &str { self.base.description() }
    fn category(&self) -> Category { self.base.category() }
    fn severity(&self) -> Severity { self.base.severity() }
    fn is_enabled(&self) -> bool { self.base.is_enabled() }

    async fn scan(&self, target: &TypeScriptSourceFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        let mut parser = match TypeScriptParser::new() {
            Ok(p) => p,
            Err(_) => return violations,
        };

        let tree = match parser.parse(&target.content) {
            Ok(t) => t,
            Err(_) => return violations,
        };

        // Find 'any' type annotations
        let type_nodes = parser.find_nodes(&tree, &target.content, "predefined_type");
        for node_info in type_nodes {
            if node_info.text == "any" {
                let mut v = self.base.create_violation(
                    &target.path.to_string_lossy(),
                    "Found 'any' type - use specific type or 'unknown'",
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
// TS-004: No debugger
// ============================================================================

pub struct TS004NoDebugger {
    base: AbstractScanner,
}

impl TS004NoDebugger {
    pub fn new() -> Result<Self, crate::SwqError> {
        Ok(Self {
            base: AbstractScanner::new("TS-004")?,
        })
    }
}

#[async_trait]
impl Scanner<TypeScriptSourceFile> for TS004NoDebugger {
    fn scanner_id(&self) -> &str { self.base.scanner_id() }
    fn name(&self) -> &str { self.base.name() }
    fn description(&self) -> &str { self.base.description() }
    fn category(&self) -> Category { self.base.category() }
    fn severity(&self) -> Severity { self.base.severity() }
    fn is_enabled(&self) -> bool { self.base.is_enabled() }

    async fn scan(&self, target: &TypeScriptSourceFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        let mut parser = match TypeScriptParser::new() {
            Ok(p) => p,
            Err(_) => return violations,
        };

        let tree = match parser.parse(&target.content) {
            Ok(t) => t,
            Err(_) => return violations,
        };

        // Find debugger statements
        let debugger_nodes = parser.find_nodes(&tree, &target.content, "debugger_statement");
        for node_info in debugger_nodes {
            let mut v = self.base.create_violation(
                &target.path.to_string_lossy(),
                "Found debugger statement - remove before committing",
            );
            v = v.at_file(
                target.path.clone(),
                node_info.node.start_position().row + 1,
                node_info.node.start_position().column + 1,
            );
            violations.push(v);
        }

        violations
    }
}

// ============================================================================
// TypeScript Rule Provider
// ============================================================================

pub struct TypeScriptRuleProvider {
    scanners: Vec<Box<dyn Scanner<TypeScriptSourceFile>>>,
}

impl TypeScriptRuleProvider {
    pub fn new() -> Result<Self, crate::SwqError> {
        // Load rules from YAML first
        let config_path = std::path::Path::new("config/typescript/code-quality-rules.yaml");
        if config_path.exists() {
            crate::scanner::base::load_rules_from_file(config_path)?;
        }

        let scanners: Vec<Box<dyn Scanner<TypeScriptSourceFile>>> = vec![
            Box::new(TS001NoConsoleLog::new()?),
            Box::new(TS002NoAny::new()?),
            Box::new(TS004NoDebugger::new()?),
            // Add more rules here...
        ];

        Ok(Self { scanners })
    }
}

impl ScannerProvider<TypeScriptSourceFile> for TypeScriptRuleProvider {
    fn scanners(&self) -> Vec<Box<dyn Scanner<TypeScriptSourceFile>>> {
        vec![] // TODO: Fix lifetime issue
    }

    fn provider_id(&self) -> &str {
        "typescript-quality-rules"
    }

    fn name(&self) -> &str {
        "TypeScript Code Quality Rules"
    }

    fn priority(&self) -> i32 {
        70
    }
}
