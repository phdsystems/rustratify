//! L5: Facade for documentation scanner
//!
//! This crate provides a unified API for documentation scanning.
//!
//! # Example
//!
//! ```rust,ignore
//! use docscan::DocscanService;
//! use docscan::DocumentationService;
//!
//! #[tokio::main]
//! async fn main() {
//!     let service = DocscanService::new();
//!     let report = service.scan_project("/path/to/project").await.unwrap();
//!     println!("Compliance: {:.1}%", report.overall_compliance);
//! }
//! ```

// Re-export API traits and types (consumer-facing)
pub use docscan_api::{
    BrokenLink, BrokenLinkReason, DocumentationConfig, DocumentationReport, DocumentationService,
    FileValidation, FolderViolation, FolderViolationType, LinkType, ModuleReport,
    NullProgressListener, ScanProgressListener, ServiceError, ServiceResult,
};

// Re-export SPI traits (for advanced users)
pub use docscan_spi::{
    ContentValidator, DocumentationScanner, FileChecker, ModuleDetector, ModuleInfo, ScanError,
    ScanResult,
};

// Re-export core implementations
pub use docscan_core::{DocscanService, FileSystemScanner, MarkdownValidator, ScanCache};

/// Convenience function to scan a project with default settings
pub async fn scan_project(project_path: &str) -> ServiceResult<DocumentationReport> {
    let service = DocscanService::new();
    service.scan_project(project_path).await
}

/// Convenience function to scan a project with custom config
pub async fn scan_project_with_config(
    project_path: &str,
    config: &DocumentationConfig,
) -> ServiceResult<DocumentationReport> {
    let service = DocscanService::new();
    service.scan_project_with_config(project_path, config).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = DocumentationConfig::default();
        assert_eq!(config.root_compulsory.len(), 5);
        assert_eq!(config.module_compulsory.len(), 10);
    }

    #[test]
    fn test_service_creation() {
        let _service = DocscanService::new();
    }
}
