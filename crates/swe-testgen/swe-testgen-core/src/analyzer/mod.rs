//! Code analysis module for extracting testable units and their characteristics.
//!
//! This module provides tools for analyzing parsed code to identify testable units,
//! extract dependencies, and infer behavioral patterns that inform test generation.

mod coverage_analyzer;
mod code_analyzer;

pub use coverage_analyzer::{
    CoverageAnalyzer, CoverageError, CoverageGap, CoverageReport, FileCoverage, FunctionCoverage,
    GapType, PrioritizedGap,
};
pub use code_analyzer::CodeAnalyzer;
