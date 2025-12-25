//! Documentation service trait

use async_trait::async_trait;

use docscan_common::{DocumentationConfig, DocumentationReport};

use crate::ServiceResult;

/// Service trait for documentation scanning
///
/// This is the main entry point for consumers of the documentation scanner.
#[async_trait]
pub trait DocumentationService: Send + Sync {
    /// Scan project documentation
    ///
    /// This will scan the project at the given path and return a report
    /// of documentation compliance.
    async fn scan_project(&self, project_path: &str) -> ServiceResult<DocumentationReport>;

    /// Scan project with custom configuration
    async fn scan_project_with_config(
        &self,
        project_path: &str,
        config: &DocumentationConfig,
    ) -> ServiceResult<DocumentationReport>;

    /// Get cached report if available
    ///
    /// Returns None if no cached report exists or the cache has expired.
    async fn get_cached_report(&self, project_path: &str) -> Option<DocumentationReport>;

    /// Invalidate cached report for a project
    async fn invalidate_cache(&self, project_path: &str);

    /// Check if a project has been scanned
    async fn is_scanned(&self, project_path: &str) -> bool;
}

/// Event listener for scan progress
pub trait ScanProgressListener: Send + Sync {
    /// Called when scan starts
    fn on_scan_start(&self, project_path: &str);

    /// Called when a module is being scanned
    fn on_module_scan(&self, module_name: &str, progress: f64);

    /// Called when scan completes
    fn on_scan_complete(&self, report: &DocumentationReport);

    /// Called when scan fails
    fn on_scan_error(&self, error: &str);
}

/// Null implementation of progress listener
pub struct NullProgressListener;

impl ScanProgressListener for NullProgressListener {
    fn on_scan_start(&self, _project_path: &str) {}
    fn on_module_scan(&self, _module_name: &str, _progress: f64) {}
    fn on_scan_complete(&self, _report: &DocumentationReport) {}
    fn on_scan_error(&self, _error: &str) {}
}
