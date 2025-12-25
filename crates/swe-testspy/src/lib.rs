//! swe-testspy - Test enforcement tool for detecting mock violations
//!
//! This crate detects mock usage violations in integration and contract tests,
//! enforcing the rule that these test types should use real services.
//!
//! # Rules Enforced
//!
//! | Test Type   | Mocks Allowed |
//! |-------------|---------------|
//! | Unit        | YES           |
//! | Integration | NO            |
//! | E2E         | YES (fixtures)|
//! | Contract    | NO            |
//!
//! # Example
//!
//! ```rust,no_run
//! use swe_testspy::{Scanner, OutputFormat, reporter};
//! use std::path::Path;
//!
//! let scanner = Scanner::new();
//! let result = scanner.scan(Path::new("."));
//!
//! if result.has_violations() {
//!     reporter::report(&result, OutputFormat::Terminal).unwrap();
//!     std::process::exit(1);
//! }
//! ```

pub mod classifier;
pub mod detector;
pub mod reporter;
pub mod scanner;
pub mod types;

// Re-export main types for convenience
pub use classifier::{classify_test_file, detect_language, is_test_file};
pub use detector::MockDetector;
pub use scanner::{ScanConfig, Scanner};
pub use types::{
    FileCounts, Language, MockPatternType, MockViolation, OutputFormat, ScanResult, TestType,
};
