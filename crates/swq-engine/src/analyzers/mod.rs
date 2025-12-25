//! Tool-wrapping analyzers
//!
//! Follows Java swq-core pattern: wrap existing tools (Clippy, ESLint, etc.)
//! instead of reimplementing all rules from scratch.

pub mod clippy;
pub mod eslint;
pub mod coverage;

pub use clippy::ClippyAnalyzer;
pub use eslint::EslintAnalyzer;
pub use coverage::CoverageAnalyzer;
