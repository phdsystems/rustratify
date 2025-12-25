//! AST-based provider interface for advanced code analysis

use async_trait::async_trait;
use fql_common::{FqlError, Result};
use std::path::PathBuf;

// Re-use ContentMatch from the content module since the structure is the same
use crate::content::ContentMatch;

/// Provider trait for AST-based code analysis
///
/// This trait provides methods for searching code using Abstract Syntax Tree
/// parsing, enabling more precise searches than simple text matching.
#[async_trait]
pub trait AstProvider: Send + Sync {
    /// Find pattern matches in code comments
    ///
    /// # Arguments
    /// * `pattern` - The search pattern to find in comments
    /// * `paths` - Files to search in
    ///
    /// # Returns
    /// Vector of matches found in comments across all files
    ///
    /// # Notes
    /// This method uses AST parsing to identify comment nodes and searches
    /// only within those nodes, avoiding false matches in string literals
    /// or actual code.
    async fn find_in_comments(
        &self,
        pattern: &str,
        paths: &[PathBuf],
    ) -> Result<Vec<ContentMatch>>;

    /// Find pattern matches in string literals
    ///
    /// # Arguments
    /// * `pattern` - The search pattern to find in string literals
    /// * `paths` - Files to search in
    ///
    /// # Returns
    /// Vector of matches found in string literals across all files
    ///
    /// # Notes
    /// This method uses AST parsing to identify string literal nodes and
    /// searches only within those nodes, avoiding false matches in comments
    /// or actual code.
    async fn find_in_strings(
        &self,
        pattern: &str,
        paths: &[PathBuf],
    ) -> Result<Vec<ContentMatch>>;
}
