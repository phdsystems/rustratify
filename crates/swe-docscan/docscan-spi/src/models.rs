//! Shared model types for documentation scanner
//!
//! This module contains the data models that are shared across all layers.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Types of links found in documentation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum LinkType {
    InternalFile,
    Anchor,
    CrossFileAnchor,
    ExternalUrl,
}

/// Reasons why a link might be broken
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum BrokenLinkReason {
    FileNotFound,
    AnchorNotFound,
    InvalidPath,
}

/// Information about a broken link found during validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrokenLink {
    pub source_file: String,
    pub line_number: usize,
    pub link_text: String,
    pub link_target: String,
    pub link_type: LinkType,
    pub reason: BrokenLinkReason,
}

/// A folder structure violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FolderViolation {
    /// Path to the violating folder
    pub path: String,
    /// Type of violation
    pub violation_type: FolderViolationType,
    /// Human-readable message
    pub message: String,
}

/// Types of folder violations
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FolderViolationType {
    /// Folder is not in the allowed list
    UnauthorizedFolder,
    /// Folder is nested too deep (e.g., adr/2024/)
    NestedFolder,
    /// Folder is outside SDLC structure
    OutsideSdlc,
}

impl FolderViolation {
    pub fn unauthorized(path: impl Into<String>) -> Self {
        let path = path.into();
        Self {
            message: format!("Unauthorized folder '{}' - only adr/, papers/, guides/, uxui/ allowed", path),
            path,
            violation_type: FolderViolationType::UnauthorizedFolder,
        }
    }

    pub fn nested(path: impl Into<String>) -> Self {
        let path = path.into();
        Self {
            message: format!("Nested folder '{}' - no subdirectories allowed in adr/, papers/, guides/", path),
            path,
            violation_type: FolderViolationType::NestedFolder,
        }
    }

    pub fn outside_sdlc(path: impl Into<String>) -> Self {
        let path = path.into();
        Self {
            message: format!("Folder '{}' is outside SDLC structure", path),
            path,
            violation_type: FolderViolationType::OutsideSdlc,
        }
    }
}

/// Validation result for a single documentation file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileValidation {
    /// Relative path from module/project root
    pub path: String,
    /// Whether the file exists
    pub exists: bool,
    /// Whether TLDR is present (None if file doesn't exist)
    pub has_tldr: Option<bool>,
    /// Whether TOC is present (None if file doesn't exist or <3 sections)
    pub has_toc: Option<bool>,
    /// Number of H2 sections in the document
    pub section_count: Option<usize>,
}

impl FileValidation {
    /// Create a validation for a missing file
    pub fn missing(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            exists: false,
            has_tldr: None,
            has_toc: None,
            section_count: None,
        }
    }

    /// Create a validation for an existing file
    pub fn found(
        path: impl Into<String>,
        has_tldr: bool,
        has_toc: bool,
        section_count: usize,
    ) -> Self {
        Self {
            path: path.into(),
            exists: true,
            has_tldr: Some(has_tldr),
            has_toc: Some(has_toc),
            section_count: Some(section_count),
        }
    }

    /// Check if the file has any issues
    pub fn has_issues(&self) -> bool {
        !self.exists
            || self.has_tldr == Some(false)
            || (self.section_count.unwrap_or(0) >= 3 && self.has_toc == Some(false))
    }
}

/// Documentation report for a single module
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleReport {
    /// Module name (e.g., "swe-terminal")
    pub module_name: String,
    /// Full path to module root
    pub module_path: String,
    /// Validation results for each compulsory file
    pub files: Vec<FileValidation>,
    /// Compliance percentage (0-100)
    pub compliance_percentage: f64,
    /// Number of missing files
    pub missing_count: usize,
    /// Number of files with issues (missing TLDR/TOC)
    pub issues_count: usize,
}

impl ModuleReport {
    /// Create a new module report
    pub fn new(module_name: impl Into<String>, module_path: impl Into<String>) -> Self {
        Self {
            module_name: module_name.into(),
            module_path: module_path.into(),
            files: Vec::new(),
            compliance_percentage: 0.0,
            missing_count: 0,
            issues_count: 0,
        }
    }

    /// Add a file validation and update statistics
    pub fn add_file(&mut self, validation: FileValidation) {
        if !validation.exists {
            self.missing_count += 1;
        }
        if validation.has_issues() {
            self.issues_count += 1;
        }
        self.files.push(validation);
        self.recalculate_compliance();
    }

    fn recalculate_compliance(&mut self) {
        if self.files.is_empty() {
            self.compliance_percentage = 100.0;
            return;
        }
        let present = self.files.iter().filter(|f| f.exists).count();
        self.compliance_percentage = (present as f64 / self.files.len() as f64) * 100.0;
    }
}

/// Complete documentation scan report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentationReport {
    /// Path to the scanned project
    pub project_path: String,
    /// Timestamp of the scan
    pub scan_timestamp: DateTime<Utc>,
    /// Overall compliance percentage
    pub overall_compliance: f64,
    /// Validation results for root documentation
    pub root_files: Vec<FileValidation>,
    /// Reports for each module
    pub modules: Vec<ModuleReport>,
    /// Total number of required files
    pub total_required: usize,
    /// Total number of present files
    pub total_present: usize,
    /// Total number of missing files
    pub total_missing: usize,
    /// Paths of files missing TLDR
    pub files_missing_tldr: Vec<String>,
    /// Paths of files missing TOC
    pub files_missing_toc: Vec<String>,
    /// Folder structure violations
    pub folder_violations: Vec<FolderViolation>,
    /// Broken links found in documentation
    pub broken_links: Vec<BrokenLink>,
}

impl DocumentationReport {
    /// Create a new empty report
    pub fn new(project_path: impl Into<String>) -> Self {
        Self {
            project_path: project_path.into(),
            scan_timestamp: Utc::now(),
            overall_compliance: 0.0,
            root_files: Vec::new(),
            modules: Vec::new(),
            total_required: 0,
            total_present: 0,
            total_missing: 0,
            files_missing_tldr: Vec::new(),
            files_missing_toc: Vec::new(),
            folder_violations: Vec::new(),
            broken_links: Vec::new(),
        }
    }

    /// Add a folder violation
    pub fn add_folder_violation(&mut self, violation: FolderViolation) {
        self.folder_violations.push(violation);
    }

    /// Finalize the report by calculating totals
    pub fn finalize(&mut self) {
        // Count root files
        self.total_required = self.root_files.len();
        self.total_present = self.root_files.iter().filter(|f| f.exists).count();

        // Collect root TLDR/TOC issues
        for file in &self.root_files {
            if file.exists {
                if file.has_tldr == Some(false) {
                    self.files_missing_tldr.push(file.path.clone());
                }
                if file.section_count.unwrap_or(0) >= 3 && file.has_toc == Some(false) {
                    self.files_missing_toc.push(file.path.clone());
                }
            }
        }

        // Count module files
        for module in &self.modules {
            self.total_required += module.files.len();
            self.total_present += module.files.iter().filter(|f| f.exists).count();

            for file in &module.files {
                if file.exists {
                    let full_path = format!("{}/{}", module.module_name, file.path);
                    if file.has_tldr == Some(false) {
                        self.files_missing_tldr.push(full_path.clone());
                    }
                    if file.section_count.unwrap_or(0) >= 3 && file.has_toc == Some(false) {
                        self.files_missing_toc.push(full_path);
                    }
                }
            }
        }

        self.total_missing = self.total_required - self.total_present;

        // Calculate overall compliance
        if self.total_required > 0 {
            self.overall_compliance = (self.total_present as f64 / self.total_required as f64) * 100.0;
        } else {
            self.overall_compliance = 100.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_validation_missing() {
        let validation = FileValidation::missing("README.md");
        assert!(!validation.exists);
        assert!(validation.has_issues());
    }

    #[test]
    fn test_file_validation_found() {
        let validation = FileValidation::found("README.md", true, true, 5);
        assert!(validation.exists);
        assert!(!validation.has_issues());
    }

    #[test]
    fn test_file_validation_found_no_tldr() {
        let validation = FileValidation::found("README.md", false, true, 5);
        assert!(validation.exists);
        assert!(validation.has_issues());
    }

    #[test]
    fn test_module_report() {
        let mut report = ModuleReport::new("swe-terminal", "/path/to/swe-terminal");
        report.add_file(FileValidation::found("README.md", true, true, 5));
        report.add_file(FileValidation::missing("doc/overview.md"));

        assert_eq!(report.compliance_percentage, 50.0);
        assert_eq!(report.missing_count, 1);
    }

    #[test]
    fn test_documentation_report_finalize() {
        let mut report = DocumentationReport::new("/project");
        report.root_files.push(FileValidation::found("README.md", true, true, 5));
        report.root_files.push(FileValidation::missing("doc/overview.md"));

        let mut module = ModuleReport::new("module-a", "/project/crates/module-a");
        module.add_file(FileValidation::found("README.md", false, true, 3));
        report.modules.push(module);

        report.finalize();

        assert_eq!(report.total_required, 3);
        assert_eq!(report.total_present, 2);
        assert_eq!(report.total_missing, 1);
        assert_eq!(report.files_missing_tldr.len(), 1);
    }
}
