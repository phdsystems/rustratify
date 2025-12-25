//! # swe-codeguard
//!
//! File change detection and import reference tracking for SWE Studio.
//!
//! This crate provides:
//! - Import/reference analysis for multiple languages
//! - File system watching for external changes
//! - Import path updating after file moves/renames
//!
//! ## Usage
//!
//! ```rust,ignore
//! use swe_codeguard::{analyze_references, update_imports, FileWatcher};
//!
//! // Analyze references to a file
//! let analysis = analyze_references("/project", "src/Button.tsx")?;
//! println!("Found {} importing files", analysis.importing_files.len());
//!
//! // Update imports after a rename
//! let result = update_imports(
//!     "/project",
//!     "src/Button.tsx",
//!     "src/PrimaryButton.tsx",
//!     &analysis.importing_files.iter().map(|f| f.source_file.clone()).collect::<Vec<_>>(),
//! )?;
//! ```

pub mod analyzer;
pub mod patterns;
pub mod updater;
pub mod watcher;

// Re-export main types and functions
pub use analyzer::{analyze_references, FileReference, ImpactAnalysis, ReferenceType};
pub use patterns::{Language, LANGUAGE_PATTERNS};
pub use updater::{update_imports, UpdateResult};
pub use watcher::{FileChangeEvent, FileChangeType, FileWatcher};

use thiserror::Error;

/// Errors that can occur during CodeGuard operations
#[derive(Error, Debug)]
pub enum CodeGuardError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("File not found: {0}")]
    FileNotFound(String),

    #[error("Invalid path: {0}")]
    InvalidPath(String),

    #[error("Watcher error: {0}")]
    WatcherError(String),

    #[error("Pattern error: {0}")]
    PatternError(#[from] regex::Error),

    #[error("Update failed: {0}")]
    UpdateFailed(String),
}

pub type Result<T> = std::result::Result<T, CodeGuardError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = CodeGuardError::FileNotFound("test.ts".to_string());
        assert_eq!(err.to_string(), "File not found: test.ts");
    }
}
