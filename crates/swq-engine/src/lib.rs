//! # SWQ Engine
//!
//! Multi-language code quality engine with auto-fix capabilities.
//!
//! Follows Java swq-engine architecture:
//! - YAML for rule metadata (name, severity, fix, reference)
//! - Code for detection logic (Scanner implementations)
//! - ScannerProvider SPI for plugin discovery
//!
//! Supports: TypeScript, JavaScript, Rust, Python, Java, Go, C/C++

pub mod analyzers;
pub mod api;
pub mod core;
pub mod languages;
pub mod remediation;
pub mod rules;
pub mod scanner;

// Re-exports for convenience
pub use api::{
    analyzer::{AnalyzerConfig, AnalyzerType, QualityAnalyzer},
    config::SwqConfig,
    error::SwqError,
    fixer::{AutoFixer, FixResult},
    violation::{Severity, Violation},
};

pub use core::{
    orchestrator::QualityOrchestrator,
    scanner::SwqScanner,
};

pub use languages::Language;

pub use rules::definition::RuleDefinition;

pub use analyzers::{ClippyAnalyzer, EslintAnalyzer, CoverageAnalyzer};
