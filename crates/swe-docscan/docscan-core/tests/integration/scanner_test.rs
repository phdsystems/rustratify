//! Integration tests for FileSystemScanner
//!
//! These tests verify the scanner works correctly with real filesystem structures.

use std::path::PathBuf;

use docscan_common::{DocumentationConfig, FolderViolationType};
use docscan_core::{FileSystemScanner, MarkdownValidator};
use docscan_spi::{DocumentationScanner, FileChecker, ModuleDetector};

/// Get the path to test fixtures
fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

#[test]
fn test_detect_modules_in_real_crates_directory() {
    let project_path = fixture_path("valid-project");
    let scanner = FileSystemScanner::new();
    let config = DocumentationConfig::default();

    let modules = scanner
        .detect_modules(&project_path, &config)
        .expect("Module detection should succeed");

    assert_eq!(
        modules.len(),
        1,
        "Should detect exactly one module in valid-project"
    );
    assert_eq!(modules[0].name, "test-mod");
    assert!(modules[0].path.ends_with("test-mod"));
}

#[test]
fn test_detect_multiple_modules() {
    let project_path = fixture_path("missing-docs");
    let scanner = FileSystemScanner::new();
    let config = DocumentationConfig::default();

    let modules = scanner
        .detect_modules(&project_path, &config)
        .expect("Module detection should succeed");

    assert_eq!(
        modules.len(),
        1,
        "Should detect module in missing-docs fixture"
    );
    assert_eq!(modules[0].name, "incomplete-mod");
}

#[test]
fn test_validate_tldr_in_real_markdown() {
    let project_path = fixture_path("valid-project");
    let scanner = FileSystemScanner::new();
    let validator = MarkdownValidator::new();

    let validation = scanner
        .check_file(&project_path, "README.md", &validator)
        .expect("File check should succeed");

    assert!(validation.exists, "README.md should exist");
    assert_eq!(
        validation.has_tldr,
        Some(true),
        "README.md should have TLDR"
    );
}

#[test]
fn test_validate_toc_in_real_markdown() {
    let project_path = fixture_path("valid-project");
    let scanner = FileSystemScanner::new();
    let validator = MarkdownValidator::new();

    let validation = scanner
        .check_file(&project_path, "doc/overview.md", &validator)
        .expect("File check should succeed");

    assert!(validation.exists, "overview.md should exist");
    assert_eq!(validation.has_toc, Some(true), "Should have TOC");
    assert!(
        validation.section_count.unwrap_or(0) >= 3,
        "Should have 3+ sections"
    );
}

#[test]
fn test_missing_tldr_detection() {
    let project_path = fixture_path("missing-docs");
    let scanner = FileSystemScanner::new();
    let validator = MarkdownValidator::new();

    let validation = scanner
        .check_file(
            &project_path.join("crates/incomplete-mod"),
            "README.md",
            &validator,
        )
        .expect("File check should succeed");

    assert!(validation.exists, "README.md should exist");
    assert_eq!(
        validation.has_tldr,
        Some(false),
        "Should detect missing TLDR"
    );
}

#[test]
fn test_folder_violations_outside_sdlc() {
    let project_path = fixture_path("folder-violations");
    let scanner = FileSystemScanner::new();
    let config = DocumentationConfig::default();

    let report = scanner
        .scan(&project_path, &config)
        .expect("Scan should succeed");

    let outside_sdlc_violations: Vec<_> = report
        .folder_violations
        .iter()
        .filter(|v| v.violation_type == FolderViolationType::OutsideSdlc)
        .collect();

    assert!(
        !outside_sdlc_violations.is_empty(),
        "Should detect folder outside SDLC structure (misc)"
    );

    let has_misc = outside_sdlc_violations.iter().any(|v| v.path.contains("misc"));
    assert!(has_misc, "Should detect 'misc' folder as outside SDLC");
}

#[test]
fn test_folder_violations_unauthorized_subfolder() {
    let project_path = fixture_path("folder-violations");
    let scanner = FileSystemScanner::new();
    let config = DocumentationConfig::default();

    let report = scanner
        .scan(&project_path, &config)
        .expect("Scan should succeed");

    let unauthorized_violations: Vec<_> = report
        .folder_violations
        .iter()
        .filter(|v| v.violation_type == FolderViolationType::UnauthorizedFolder)
        .collect();

    assert!(
        !unauthorized_violations.is_empty(),
        "Should detect unauthorized subfolder (tmp)"
    );

    let has_tmp = unauthorized_violations
        .iter()
        .any(|v| v.path.contains("tmp"));
    assert!(has_tmp, "Should detect 'tmp' as unauthorized subfolder");
}

#[test]
fn test_full_scan_with_valid_project() {
    let project_path = fixture_path("valid-project");
    let scanner = FileSystemScanner::new();
    let config = DocumentationConfig::default();

    let report = scanner
        .scan(&project_path, &config)
        .expect("Scan should succeed");

    assert!(!report.root_files.is_empty(), "Should scan root files");
    assert_eq!(report.modules.len(), 1, "Should detect one module");
    assert_eq!(report.modules[0].module_name, "test-mod");

    // Verify module has documentation files
    assert!(
        !report.modules[0].files.is_empty(),
        "Module should have file validations"
    );
}

#[test]
fn test_full_scan_with_missing_docs() {
    let project_path = fixture_path("missing-docs");
    let scanner = FileSystemScanner::new();
    let config = DocumentationConfig::default();

    let report = scanner
        .scan(&project_path, &config)
        .expect("Scan should succeed");

    // Check that we detect missing files
    assert!(
        report.total_missing > 0,
        "Should detect missing documentation files"
    );

    // Check that we detect TLDR issues
    assert!(
        !report.files_missing_tldr.is_empty(),
        "Should detect files missing TLDR"
    );
}

#[test]
fn test_scanner_caching() {
    let project_path = fixture_path("valid-project");
    let scanner = FileSystemScanner::new();
    let config = DocumentationConfig::default();

    // First scan
    let report1 = scanner
        .scan(&project_path, &config)
        .expect("First scan should succeed");

    // Second scan should use cache
    let report2 = scanner
        .scan(&project_path, &config)
        .expect("Second scan should succeed");

    // Timestamps should be identical (cached)
    assert_eq!(
        report1.scan_timestamp, report2.scan_timestamp,
        "Cached report should have same timestamp"
    );

    // Invalidate cache
    scanner.invalidate_cache(&project_path);

    // Third scan should generate new report
    let report3 = scanner
        .scan(&project_path, &config)
        .expect("Third scan should succeed");

    // Timestamp should be different (new scan)
    assert_ne!(
        report1.scan_timestamp, report3.scan_timestamp,
        "New scan should have different timestamp after cache invalidation"
    );
}

#[test]
fn test_custom_config_integration() {
    let project_path = fixture_path("valid-project");
    let scanner = FileSystemScanner::new();

    // Create custom config with only README.md required
    let config = DocumentationConfig::default()
        .with_root_compulsory(vec!["README.md".to_string()])
        .with_module_compulsory(vec!["README.md".to_string()]);

    let report = scanner
        .scan(&project_path, &config)
        .expect("Scan with custom config should succeed");

    // Should only check README.md files
    assert_eq!(
        report.root_files.len(),
        1,
        "Should only have one root file with custom config"
    );
    assert_eq!(report.root_files[0].path, "README.md");
}

#[test]
fn test_folder_validation_can_be_disabled() {
    let project_path = fixture_path("folder-violations");
    let scanner = FileSystemScanner::new();

    let mut config = DocumentationConfig::default();
    config.validate_folders = false;

    let report = scanner
        .scan(&project_path, &config)
        .expect("Scan should succeed");

    assert!(
        report.folder_violations.is_empty(),
        "Should not detect violations when validation is disabled"
    );
}
