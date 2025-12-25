//! File system scanner implementation

use std::fs;
use std::path::Path;

use tracing::{debug, warn};
use walkdir::WalkDir;

use docscan_common::{DocumentationConfig, DocumentationReport, FileValidation, FolderViolation, ModuleReport};
use docscan_spi::{
    ContentValidator, DocumentationScanner, FileChecker, LinkValidator, ModuleDetector, ModuleInfo, ScanError,
    ScanResult,
};

use crate::{link_validator::MarkdownLinkValidator, MarkdownValidator, ScanCache};

/// File system based scanner
pub struct FileSystemScanner {
    cache: ScanCache,
    validator: MarkdownValidator,
    link_validator: MarkdownLinkValidator,
}

impl Default for FileSystemScanner {
    fn default() -> Self {
        Self::new()
    }
}

impl FileSystemScanner {
    pub fn new() -> Self {
        Self {
            cache: ScanCache::new(),
            validator: MarkdownValidator::new(),
            link_validator: MarkdownLinkValidator::new(),
        }
    }

    pub fn with_cache(cache: ScanCache) -> Self {
        Self {
            cache,
            validator: MarkdownValidator::new(),
            link_validator: MarkdownLinkValidator::new(),
        }
    }

    /// Scan root documentation files
    fn scan_root_files(
        &self,
        project_path: &Path,
        config: &DocumentationConfig,
    ) -> Vec<FileValidation> {
        config
            .root_compulsory
            .iter()
            .map(|rel_path| self.check_file(project_path, rel_path, &self.validator).unwrap_or_else(|_| FileValidation::missing(rel_path)))
            .collect()
    }

    /// Scan module documentation files
    fn scan_module(
        &self,
        module: &ModuleInfo,
        config: &DocumentationConfig,
    ) -> ModuleReport {
        let mut report = ModuleReport::new(&module.name, module.path.display().to_string());

        for rel_path in &config.module_compulsory {
            let validation = self
                .check_file(&module.path, rel_path, &self.validator)
                .unwrap_or_else(|_| FileValidation::missing(rel_path));
            report.add_file(validation);
        }

        report
    }

    /// Scan for folder structure violations in doc/ directory
    fn scan_folder_violations(
        &self,
        doc_path: &Path,
        config: &DocumentationConfig,
    ) -> Vec<FolderViolation> {
        let mut violations = Vec::new();

        if !doc_path.exists() || !config.validate_folders {
            return violations;
        }

        // Walk the doc directory
        for entry in WalkDir::new(doc_path)
            .min_depth(1)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_dir() {
                continue;
            }

            let rel_path = entry
                .path()
                .strip_prefix(doc_path)
                .unwrap_or(entry.path());
            let rel_str = rel_path.display().to_string();

            // Get path components
            let components: Vec<&str> = rel_str.split('/').filter(|s| !s.is_empty()).collect();

            if components.is_empty() {
                continue;
            }

            let first_component = components[0];

            // Check if first level is an SDLC folder
            if !config.sdlc_folders.contains(&first_component.to_string()) {
                // Not an SDLC folder - check if it's at root level of doc/
                if components.len() == 1 {
                    violations.push(FolderViolation::outside_sdlc(&rel_str));
                }
                continue;
            }

            // Inside an SDLC folder - check subfolders
            if components.len() >= 2 {
                let subfolder = components[1];

                // Check if subfolder is allowed
                if !config.allowed_subfolders.contains(&subfolder.to_string()) {
                    violations.push(FolderViolation::unauthorized(&rel_str));
                    continue;
                }

                // Check for nested folders (depth > 2)
                if components.len() > 2 {
                    violations.push(FolderViolation::nested(&rel_str));
                }
            }
        }

        violations
    }
}

impl ModuleDetector for FileSystemScanner {
    fn detect_modules(
        &self,
        project_path: &Path,
        config: &DocumentationConfig,
    ) -> ScanResult<Vec<ModuleInfo>> {
        let mut modules = Vec::new();

        for module_dir in &config.module_directories {
            let search_path = project_path.join(module_dir);
            if !search_path.exists() {
                debug!("Module directory not found: {}", search_path.display());
                continue;
            }

            // Walk the module directory looking for module markers
            for entry in WalkDir::new(&search_path)
                .max_depth(2)
                .into_iter()
                .filter_map(|e| e.ok())
            {
                let file_name = entry.file_name().to_string_lossy();

                // Check if this file matches any module marker
                if config.module_markers.iter().any(|m| m == file_name.as_ref()) {
                    if let Some(parent) = entry.path().parent() {
                        // Skip if this is the workspace root Cargo.toml
                        if parent == project_path {
                            continue;
                        }

                        let module_name = parent
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default();

                        // Skip if module name is empty or is a hidden directory
                        if module_name.is_empty() || module_name.starts_with('.') {
                            continue;
                        }

                        modules.push(ModuleInfo {
                            name: module_name,
                            path: parent.to_path_buf(),
                        });
                    }
                }
            }
        }

        // Sort modules by name for consistent ordering
        modules.sort_by(|a, b| a.name.cmp(&b.name));

        debug!("Detected {} modules", modules.len());
        Ok(modules)
    }
}

impl FileChecker for FileSystemScanner {
    fn check_file(
        &self,
        base_path: &Path,
        relative_path: &str,
        validator: &dyn ContentValidator,
    ) -> ScanResult<FileValidation> {
        let full_path = base_path.join(relative_path);

        if !full_path.exists() {
            return Ok(FileValidation::missing(relative_path));
        }

        // Read and validate content
        match fs::read_to_string(&full_path) {
            Ok(content) => {
                let (has_tldr, has_toc, section_count) = validator.validate_content(&content);
                Ok(FileValidation::found(
                    relative_path,
                    has_tldr,
                    has_toc,
                    section_count,
                ))
            }
            Err(e) => {
                warn!(
                    "Failed to read file {}: {}",
                    full_path.display(),
                    e
                );
                // File exists but couldn't be read - treat as found but with no validation
                Ok(FileValidation::found(relative_path, true, true, 0))
            }
        }
    }
}

impl DocumentationScanner for FileSystemScanner {
    fn scan(
        &self,
        project_path: &Path,
        config: &DocumentationConfig,
    ) -> ScanResult<DocumentationReport> {
        let path_str = project_path.display().to_string();

        // Check cache first
        if let Some(cached) = self.cache.get(&path_str) {
            debug!("Returning cached report for {}", path_str);
            return Ok(cached);
        }

        // Validate project path
        if !project_path.exists() {
            return Err(ScanError::ProjectNotFound(path_str));
        }

        debug!("Scanning project: {}", path_str);

        let mut report = DocumentationReport::new(&path_str);

        // Scan root files
        report.root_files = self.scan_root_files(project_path, config);

        // Detect and scan modules
        let modules = self.detect_modules(project_path, config)?;
        for module in &modules {
            let module_report = self.scan_module(module, config);
            report.modules.push(module_report);
        }

        // Scan for folder violations in root doc/
        let root_doc_path = project_path.join("doc");
        for violation in self.scan_folder_violations(&root_doc_path, config) {
            report.add_folder_violation(violation);
        }

        // Scan for folder violations in each module's doc/
        for module in &modules {
            let module_doc_path = module.path.join("doc");
            for mut violation in self.scan_folder_violations(&module_doc_path, config) {
                // Prefix violation path with module name
                violation.path = format!("{}/doc/{}", module.name, violation.path);
                violation.message = format!("[{}] {}", module.name, violation.message);
                report.add_folder_violation(violation);
            }
        }

        // Validate links if enabled
        if config.validate_links || config.validate_anchors {
            debug!("Validating links in documentation files");

            // Collect all markdown files to validate
            let mut files_to_validate = Vec::new();

            // Add root files that exist
            for file_validation in &report.root_files {
                if file_validation.exists && file_validation.path.ends_with(".md") {
                    let full_path = project_path.join(&file_validation.path);
                    files_to_validate.push((full_path, file_validation.path.clone()));
                }
            }

            // Add module files that exist
            for module_report in &report.modules {
                let module_path = modules
                    .iter()
                    .find(|m| m.name == module_report.module_name)
                    .map(|m| &m.path);

                if let Some(base_path) = module_path {
                    for file_validation in &module_report.files {
                        if file_validation.exists && file_validation.path.ends_with(".md") {
                            let full_path = base_path.join(&file_validation.path);
                            let relative_path = format!("{}/{}", module_report.module_name, file_validation.path);
                            files_to_validate.push((full_path, relative_path));
                        }
                    }
                }
            }

            // Validate each file
            for (full_path, relative_path) in files_to_validate {
                if let Ok(content) = fs::read_to_string(&full_path) {
                    match self.link_validator.validate_file_links(
                        &full_path,
                        &content,
                        project_path,
                        config,
                    ) {
                        Ok(broken_links) => {
                            // Add broken links to report with the relative path
                            for mut broken_link in broken_links {
                                broken_link.source_file = relative_path.clone();
                                report.broken_links.push(broken_link);
                            }
                        }
                        Err(e) => {
                            warn!("Failed to validate links in {}: {:?}", full_path.display(), e);
                        }
                    }
                } else {
                    warn!("Failed to read file for link validation: {}", full_path.display());
                }
            }

            debug!("Found {} broken links", report.broken_links.len());
        }

        // Finalize report
        report.finalize();

        // Cache the result
        self.cache.set(&path_str, report.clone());

        Ok(report)
    }

    fn invalidate_cache(&self, project_path: &Path) {
        self.cache.invalidate(&project_path.display().to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use docscan_common::FolderViolationType;
    use std::fs::{self, File};
    use std::io::Write;
    use tempfile::tempdir;

    fn create_test_file(path: &Path, content: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let mut file = File::create(path).unwrap();
        file.write_all(content.as_bytes()).unwrap();
    }

    #[test]
    fn test_detect_modules() {
        let temp = tempdir().unwrap();
        let project_path = temp.path();

        // Create module structure
        fs::create_dir_all(project_path.join("crates/module-a")).unwrap();
        fs::create_dir_all(project_path.join("crates/module-b")).unwrap();
        create_test_file(
            &project_path.join("crates/module-a/Cargo.toml"),
            "[package]\nname = \"module-a\"",
        );
        create_test_file(
            &project_path.join("crates/module-b/Cargo.toml"),
            "[package]\nname = \"module-b\"",
        );

        let scanner = FileSystemScanner::new();
        let config = DocumentationConfig::default();
        let modules = scanner.detect_modules(project_path, &config).unwrap();

        assert_eq!(modules.len(), 2);
        assert_eq!(modules[0].name, "module-a");
        assert_eq!(modules[1].name, "module-b");
    }

    #[test]
    fn test_check_file_exists() {
        let temp = tempdir().unwrap();
        let project_path = temp.path();

        let content = r#"# Title

> **TLDR:** Summary here.

## Table of Contents
- [Section 1](#section-1)
- [Section 2](#section-2)
- [Section 3](#section-3)

## Section 1
## Section 2
## Section 3
"#;
        create_test_file(&project_path.join("README.md"), content);

        let scanner = FileSystemScanner::new();
        let validation = scanner
            .check_file(project_path, "README.md", &MarkdownValidator::new())
            .unwrap();

        assert!(validation.exists);
        assert_eq!(validation.has_tldr, Some(true));
        assert_eq!(validation.has_toc, Some(true));
        // 4 sections: Table of Contents + Section 1 + Section 2 + Section 3
        assert_eq!(validation.section_count, Some(4));
    }

    #[test]
    fn test_check_file_missing() {
        let temp = tempdir().unwrap();
        let scanner = FileSystemScanner::new();
        let validation = scanner
            .check_file(temp.path(), "README.md", &MarkdownValidator::new())
            .unwrap();

        assert!(!validation.exists);
        assert!(validation.has_tldr.is_none());
    }

    #[test]
    fn test_full_scan() {
        let temp = tempdir().unwrap();
        let project_path = temp.path();

        // Create root README
        create_test_file(
            &project_path.join("README.md"),
            "# Project\n\n> **TLDR:** A project.\n\n## Overview\n",
        );

        // Create module
        fs::create_dir_all(project_path.join("crates/test-module/doc")).unwrap();
        create_test_file(
            &project_path.join("crates/test-module/Cargo.toml"),
            "[package]\nname = \"test-module\"",
        );
        create_test_file(
            &project_path.join("crates/test-module/README.md"),
            "# Test Module\n\n> **TLDR:** A test module.\n",
        );

        let scanner = FileSystemScanner::new();
        let config = DocumentationConfig::default();
        let report = scanner.scan(project_path, &config).unwrap();

        assert!(!report.root_files.is_empty());
        assert_eq!(report.modules.len(), 1);
        assert_eq!(report.modules[0].module_name, "test-module");
    }

    #[test]
    fn test_folder_violations() {
        let temp = tempdir().unwrap();
        let project_path = temp.path();

        // Create valid SDLC structure
        fs::create_dir_all(project_path.join("doc/3-design/adr")).unwrap();
        fs::create_dir_all(project_path.join("doc/4-development/guides")).unwrap();

        // Create invalid folders
        fs::create_dir_all(project_path.join("doc/misc")).unwrap();  // Outside SDLC
        fs::create_dir_all(project_path.join("doc/3-design/tmp")).unwrap();  // Unauthorized subfolder
        fs::create_dir_all(project_path.join("doc/3-design/adr/2024")).unwrap();  // Nested too deep

        let scanner = FileSystemScanner::new();
        let config = DocumentationConfig::default();
        let violations = scanner.scan_folder_violations(&project_path.join("doc"), &config);

        // Should detect 3 violations
        assert_eq!(violations.len(), 3, "Expected 3 violations, got {:?}", violations);

        // Check violation types
        let outside_sdlc = violations.iter().find(|v| v.path == "misc");
        assert!(outside_sdlc.is_some(), "Should detect 'misc' as outside SDLC");
        assert_eq!(outside_sdlc.unwrap().violation_type, FolderViolationType::OutsideSdlc);

        let unauthorized = violations.iter().find(|v| v.path == "3-design/tmp");
        assert!(unauthorized.is_some(), "Should detect '3-design/tmp' as unauthorized");
        assert_eq!(unauthorized.unwrap().violation_type, FolderViolationType::UnauthorizedFolder);

        let nested = violations.iter().find(|v| v.path == "3-design/adr/2024");
        assert!(nested.is_some(), "Should detect '3-design/adr/2024' as nested");
        assert_eq!(nested.unwrap().violation_type, FolderViolationType::NestedFolder);
    }

    #[test]
    fn test_folder_violations_disabled() {
        let temp = tempdir().unwrap();
        let project_path = temp.path();

        // Create invalid folder
        fs::create_dir_all(project_path.join("doc/misc")).unwrap();

        let scanner = FileSystemScanner::new();
        let mut config = DocumentationConfig::default();
        config.validate_folders = false;  // Disable validation

        let violations = scanner.scan_folder_violations(&project_path.join("doc"), &config);

        // Should not detect any violations when disabled
        assert!(violations.is_empty(), "Should not detect violations when disabled");
    }
}
