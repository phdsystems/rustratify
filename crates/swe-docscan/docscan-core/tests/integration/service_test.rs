//! Integration tests for DocscanService
//!
//! These tests verify the service layer works correctly with real filesystem
//! structures and properly handles caching, configuration, and error cases.

use std::path::PathBuf;

use docscan_api::DocumentationService;
use docscan_common::DocumentationConfig;
use docscan_core::DocscanService;

/// Get the path to test fixtures
fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

#[tokio::test]
async fn test_service_scan_valid_project() {
    let project_path = fixture_path("valid-project");
    let service = DocscanService::new();

    let report = service
        .scan_project(&project_path.display().to_string())
        .await
        .expect("Service scan should succeed");

    assert!(!report.root_files.is_empty(), "Should scan root files");
    assert_eq!(report.modules.len(), 1, "Should detect one module");
    assert_eq!(report.modules[0].module_name, "test-mod");
}

#[tokio::test]
async fn test_service_scan_with_custom_config() {
    let project_path = fixture_path("valid-project");

    // Create custom config
    let config = DocumentationConfig::default()
        .with_root_compulsory(vec!["README.md".to_string()])
        .with_module_compulsory(vec!["README.md".to_string()]);

    let service = DocscanService::with_config(config);

    let custom_report = service
        .scan_project(&project_path.display().to_string())
        .await
        .expect("Scan with custom config should succeed");

    // Should only check README.md
    assert_eq!(
        custom_report.root_files.len(),
        1,
        "Custom config should only check README.md"
    );
    assert_eq!(custom_report.root_files[0].path, "README.md");
}

#[tokio::test]
async fn test_service_error_on_nonexistent_path() {
    let service = DocscanService::new();

    let result = service
        .scan_project("/nonexistent/path/to/project")
        .await;

    assert!(
        result.is_err(),
        "Service should return error for nonexistent path"
    );
}

#[tokio::test]
async fn test_service_caching_behavior() {
    let project_path = fixture_path("valid-project");
    let service = DocscanService::new();
    let path_str = project_path.display().to_string();

    // First scan
    let report1 = service
        .scan_project(&path_str)
        .await
        .expect("First scan should succeed");

    // Second scan should use cache
    let report2 = service
        .scan_project(&path_str)
        .await
        .expect("Second scan should succeed");

    assert_eq!(
        report1.scan_timestamp, report2.scan_timestamp,
        "Cached scans should have identical timestamps"
    );

    // Invalidate cache
    service.invalidate_cache(&path_str).await;

    // Third scan should generate new report
    let report3 = service
        .scan_project(&path_str)
        .await
        .expect("Third scan should succeed");

    assert_ne!(
        report1.scan_timestamp, report3.scan_timestamp,
        "New scan after invalidation should have different timestamp"
    );
}

#[tokio::test]
async fn test_service_is_scanned_tracking() {
    let project_path = fixture_path("valid-project");
    let service = DocscanService::new();
    let path_str = project_path.display().to_string();

    // Should be scanned after first scan
    let _ = service
        .scan_project(&path_str)
        .await
        .expect("Scan should succeed");

    let is_scanned = service.is_scanned(&path_str).await;
    assert!(is_scanned, "Project should be marked as scanned");

    // Invalid path should not be scanned
    let not_scanned = service.is_scanned("/nonexistent/path").await;
    assert!(!not_scanned, "Nonexistent path should not be scanned");
}

#[tokio::test]
async fn test_service_get_cached_report() {
    let project_path = fixture_path("valid-project");
    let service = DocscanService::new();
    let path_str = project_path.display().to_string();

    // No cache initially (or fresh scan)
    let cached = service.get_cached_report(&path_str).await;
    // This will actually scan and cache
    assert!(cached.is_some(), "Should return report for existing path");

    // Subsequent call should use cache
    let cached2 = service.get_cached_report(&path_str).await;
    assert!(cached2.is_some(), "Should return cached report");

    // Timestamps should match (from cache)
    assert_eq!(
        cached.unwrap().scan_timestamp,
        cached2.unwrap().scan_timestamp,
        "Cached reports should have same timestamp"
    );
}

#[tokio::test]
async fn test_service_with_missing_docs_project() {
    let project_path = fixture_path("missing-docs");
    let service = DocscanService::new();

    let report = service
        .scan_project(&project_path.display().to_string())
        .await
        .expect("Scan should succeed even with missing docs");

    // Should detect missing files
    assert!(
        report.total_missing > 0,
        "Should detect missing documentation files"
    );

    // Should detect TLDR issues
    assert!(
        !report.files_missing_tldr.is_empty(),
        "Should detect files missing TLDR"
    );

    // Compliance should be less than 100%
    assert!(
        report.overall_compliance < 100.0,
        "Compliance should be less than 100% with missing docs"
    );
}

#[tokio::test]
async fn test_service_with_folder_violations() {
    let project_path = fixture_path("folder-violations");
    let service = DocscanService::new();

    let report = service
        .scan_project(&project_path.display().to_string())
        .await
        .expect("Scan should succeed");

    // Should detect folder violations
    assert!(
        !report.folder_violations.is_empty(),
        "Should detect folder violations"
    );

    // Verify violation types are detected
    let has_outside_sdlc = report
        .folder_violations
        .iter()
        .any(|v| v.path.contains("misc"));
    let has_unauthorized = report
        .folder_violations
        .iter()
        .any(|v| v.path.contains("tmp"));

    assert!(has_outside_sdlc, "Should detect folder outside SDLC");
    assert!(has_unauthorized, "Should detect unauthorized subfolder");
}

#[tokio::test]
async fn test_service_scan_project_with_config() {
    let project_path = fixture_path("valid-project");
    let service = DocscanService::new();

    // Use custom config for this specific scan
    let config = DocumentationConfig::default()
        .with_root_compulsory(vec!["README.md".to_string()]);

    let report = service
        .scan_project_with_config(&project_path.display().to_string(), &config)
        .await
        .expect("Scan with config should succeed");

    assert_eq!(
        report.root_files.len(),
        1,
        "Should only check files in custom config"
    );
}

#[tokio::test]
async fn test_service_multiple_scans_different_projects() {
    let service = DocscanService::new();

    let valid_path = fixture_path("valid-project");
    let missing_path = fixture_path("missing-docs");

    // Scan both projects
    let valid_report = service
        .scan_project(&valid_path.display().to_string())
        .await
        .expect("Valid project scan should succeed");

    let missing_report = service
        .scan_project(&missing_path.display().to_string())
        .await
        .expect("Missing docs scan should succeed");

    // Reports should be different
    assert_ne!(
        valid_report.project_path, missing_report.project_path,
        "Different projects should have different paths"
    );

    // Valid project should have better compliance
    assert!(
        valid_report.overall_compliance >= missing_report.overall_compliance,
        "Valid project should have equal or better compliance"
    );
}

#[tokio::test]
async fn test_service_invalidate_specific_project() {
    let service = DocscanService::new();

    let valid_path = fixture_path("valid-project");
    let missing_path = fixture_path("missing-docs");

    // Scan both
    let valid_report1 = service
        .scan_project(&valid_path.display().to_string())
        .await
        .expect("Scan should succeed");

    let missing_report1 = service
        .scan_project(&missing_path.display().to_string())
        .await
        .expect("Scan should succeed");

    // Invalidate only valid-project
    service
        .invalidate_cache(&valid_path.display().to_string())
        .await;

    // Rescan both
    let valid_report2 = service
        .scan_project(&valid_path.display().to_string())
        .await
        .expect("Scan should succeed");

    let missing_report2 = service
        .scan_project(&missing_path.display().to_string())
        .await
        .expect("Scan should succeed");

    // Valid project should have new timestamp
    assert_ne!(
        valid_report1.scan_timestamp, valid_report2.scan_timestamp,
        "Invalidated project should have new timestamp"
    );

    // Missing docs should still be cached
    assert_eq!(
        missing_report1.scan_timestamp, missing_report2.scan_timestamp,
        "Non-invalidated project should use cache"
    );
}
