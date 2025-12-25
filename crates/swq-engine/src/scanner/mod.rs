//! Scanner SPI - Plugin Architecture for Code Quality Rules
//!
//! This module implements the Java swq-engine pattern:
//! - Scanner trait: Base interface for all scanners
//! - ScannerProvider trait: Aggregates scanners by category
//! - Violation: Output from scanning
//! - Concrete rule implementations in rules/

pub mod spi;
pub mod violation;
pub mod base;
pub mod rules;

pub use spi::{Scanner, ScannerProvider, ScannerRegistry};
pub use violation::{Violation, Severity, Category, ViolationLocation};
pub use base::{AbstractScanner, load_rules_from_file, load_rules_from_directory, get_rule};
pub use rules::{RustRuleProvider, TypeScriptRuleProvider};
