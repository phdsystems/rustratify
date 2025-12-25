//! Path matching provider interface

use async_trait::async_trait;
use fql_common::{FqlError, Result};
use std::path::{Path, PathBuf};

/// Provider trait for matching file paths using glob patterns
#[async_trait]
pub trait PathMatcher: Send + Sync {
    /// Match files using a glob pattern
    ///
    /// # Arguments
    /// * `pattern` - Glob pattern (e.g., "**/*.rs", "src/*.txt")
    /// * `root` - Root directory to search from
    ///
    /// # Returns
    /// Vector of matching file paths
    ///
    /// # Examples
    /// ```no_run
    /// use fql_spi::PathMatcher;
    /// use std::path::Path;
    ///
    /// async fn example(matcher: &impl PathMatcher) {
    ///     let matches = matcher.match_glob("**/*.rs", Path::new(".")).await.unwrap();
    ///     println!("Found {} Rust files", matches.len());
    /// }
    /// ```
    async fn match_glob(&self, pattern: &str, root: &Path) -> Result<Vec<PathBuf>>;
}
