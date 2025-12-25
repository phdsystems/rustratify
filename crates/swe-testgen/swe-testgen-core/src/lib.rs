//! Core implementation for SWE TestGen.
//!
//! This crate contains all implementations and is NOT meant for direct consumption.
//! All types are pub(crate) or only exposed to the facade.

#![doc(hidden)]  // Hide from documentation

// Internal modules - not exposed
mod parser;
mod generators;
mod template;
mod registry;
mod analyzer;
mod service;

// Re-export only what the facade needs (crate-level visibility simulation)
// In a real scenario, these would be pub but only the facade depends on core
pub use registry::{DefaultParserRegistry, DefaultGeneratorRegistry, DefaultTemplateRegistry};
pub use service::TestGenerationServiceImpl;

// Re-export parser for direct usage
pub use parser::MultiLanguageParser;

// Re-export analyzer for direct usage
pub use analyzer::{
    CoverageAnalyzer, CoverageError, CoverageGap, CoverageReport, FileCoverage, FunctionCoverage,
    GapType, PrioritizedGap, CodeAnalyzer,
};

// Re-export template for direct usage
pub use template::{
    JestTemplate, VitestTemplate, PlaywrightTemplate, PytestTemplate, RustTestTemplate,
    JUnitTemplate, MockitoTemplate, GoTestTemplate,
};
