//! Provider traits for documentation scanner
//!
//! This module defines the traits that provider implementations must fulfill.

use std::path::Path;

use crate::{
    BrokenLink, DocumentationConfig, DocumentationReport, FileValidation, LinkType, ScanResult,
};

/// Trait for content validation (TLDR, TOC detection)
pub trait ContentValidator: Send + Sync {
    /// Validate markdown content and return (has_tldr, has_toc, section_count)
    fn validate_content(&self, content: &str) -> (bool, bool, usize);

    /// Check if content has TLDR
    fn has_tldr(&self, content: &str) -> bool;

    /// Check if content has TOC
    fn has_toc(&self, content: &str) -> bool;

    /// Count H2 sections
    fn count_sections(&self, content: &str) -> usize;
}

/// Information about a detected module
#[derive(Debug, Clone)]
pub struct ModuleInfo {
    /// Module name (directory name)
    pub name: String,
    /// Full path to module
    pub path: std::path::PathBuf,
}

/// Trait for module detection
pub trait ModuleDetector: Send + Sync {
    /// Detect modules in the project
    fn detect_modules(&self, project_path: &Path, config: &DocumentationConfig) -> ScanResult<Vec<ModuleInfo>>;
}

/// Trait for file existence checking
pub trait FileChecker: Send + Sync {
    /// Check if a file exists and validate its content if it does
    fn check_file(
        &self,
        base_path: &Path,
        relative_path: &str,
        validator: &dyn ContentValidator,
    ) -> ScanResult<FileValidation>;
}

/// Main trait for documentation scanning
pub trait DocumentationScanner: Send + Sync {
    /// Scan project documentation
    fn scan(
        &self,
        project_path: &Path,
        config: &DocumentationConfig,
    ) -> ScanResult<DocumentationReport>;

    /// Invalidate cached results for a project
    fn invalidate_cache(&self, project_path: &Path);
}

/// A link extracted from markdown content
#[derive(Debug, Clone)]
pub struct ExtractedLink {
    pub text: String,
    pub target: String,
    pub line_number: usize,
    pub link_type: LinkType,
}

/// Trait for validating links in documentation files
pub trait LinkValidator: Send + Sync {
    /// Extract all links from markdown content
    fn extract_links(&self, content: &str) -> Vec<ExtractedLink>;

    /// Validate all links in a file and return broken links
    fn validate_file_links(
        &self,
        file_path: &Path,
        content: &str,
        project_root: &Path,
        config: &DocumentationConfig,
    ) -> ScanResult<Vec<BrokenLink>>;
}
