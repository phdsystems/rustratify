//! Documentation service implementation

use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;

use docscan_api::{DocumentationService, ServiceError, ServiceResult};
use docscan_common::{DocumentationConfig, DocumentationReport};
use docscan_spi::DocumentationScanner;

use crate::FileSystemScanner;

/// Default documentation service implementation
pub struct DocscanService {
    scanner: Arc<FileSystemScanner>,
    config: DocumentationConfig,
}

impl Default for DocscanService {
    fn default() -> Self {
        Self::new()
    }
}

impl DocscanService {
    /// Create a new service with default configuration
    pub fn new() -> Self {
        Self {
            scanner: Arc::new(FileSystemScanner::new()),
            config: DocumentationConfig::default(),
        }
    }

    /// Create a service with custom configuration
    pub fn with_config(config: DocumentationConfig) -> Self {
        Self {
            scanner: Arc::new(FileSystemScanner::new()),
            config,
        }
    }

    /// Create a service with a custom scanner
    pub fn with_scanner(scanner: FileSystemScanner) -> Self {
        Self {
            scanner: Arc::new(scanner),
            config: DocumentationConfig::default(),
        }
    }
}

#[async_trait]
impl DocumentationService for DocscanService {
    async fn scan_project(&self, project_path: &str) -> ServiceResult<DocumentationReport> {
        self.scan_project_with_config(project_path, &self.config)
            .await
    }

    async fn scan_project_with_config(
        &self,
        project_path: &str,
        config: &DocumentationConfig,
    ) -> ServiceResult<DocumentationReport> {
        let path = Path::new(project_path);

        self.scanner
            .scan(path, config)
            .map_err(|e| ServiceError::ScanFailed(e.to_string()))
    }

    async fn get_cached_report(&self, project_path: &str) -> Option<DocumentationReport> {
        // The scanner handles caching internally
        // Try to get from cache without triggering a new scan
        let path = Path::new(project_path);
        if path.exists() {
            // Use the internal cache
            self.scanner
                .scan(path, &self.config)
                .ok()
        } else {
            None
        }
    }

    async fn invalidate_cache(&self, project_path: &str) {
        self.scanner.invalidate_cache(Path::new(project_path));
    }

    async fn is_scanned(&self, project_path: &str) -> bool {
        self.get_cached_report(project_path).await.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    use tempfile::tempdir;

    fn create_test_file(path: &std::path::Path, content: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let mut file = File::create(path).unwrap();
        file.write_all(content.as_bytes()).unwrap();
    }

    #[tokio::test]
    async fn test_service_scan() {
        let temp = tempdir().unwrap();
        let project_path = temp.path();

        // Create minimal project structure
        create_test_file(
            &project_path.join("README.md"),
            "# Project\n\n> **TLDR:** Test project.\n",
        );

        let service = DocscanService::new();
        let report = service
            .scan_project(&project_path.display().to_string())
            .await
            .unwrap();

        assert!(!report.root_files.is_empty());
    }

    #[tokio::test]
    async fn test_service_not_found() {
        let service = DocscanService::new();
        let result = service.scan_project("/nonexistent/path").await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_service_invalidate_cache() {
        let temp = tempdir().unwrap();
        let project_path = temp.path();

        create_test_file(&project_path.join("README.md"), "# Project\n");

        let service = DocscanService::new();
        let path_str = project_path.display().to_string();

        // First scan
        let _ = service.scan_project(&path_str).await.unwrap();

        // Invalidate
        service.invalidate_cache(&path_str).await;

        // Should still work (will rescan)
        let report = service.scan_project(&path_str).await.unwrap();
        assert!(!report.root_files.is_empty());
    }
}
