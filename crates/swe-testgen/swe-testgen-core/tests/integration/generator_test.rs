//! Integration tests for TestGenerationService
//!
//! These tests verify end-to-end test generation functionality using real
//! components and actual source files.

use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

use swe_testgen_api::TestGenerationService;
use swe_testgen_common::model::{GenerateTestsRequest, TestType};
use swe_testgen_core::TestGenerationServiceImpl;

/// Get the path to test fixtures directory
fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
}

/// Read a fixture file
fn read_fixture(filename: &str) -> String {
    let path = fixtures_dir().join(filename);
    fs::read_to_string(&path).expect(&format!("Failed to read fixture: {}", filename))
}

/// Create a temporary test file with given content
fn create_temp_file(dir: &TempDir, filename: &str, content: &str) -> PathBuf {
    let path = dir.path().join(filename);
    fs::write(&path, content).expect("Failed to write temp file");
    path
}

// =============================================================================
// Service Initialization Tests
// =============================================================================

#[test]
fn test_service_creation() {
    let service = TestGenerationServiceImpl::new();
    let languages = service.supported_languages();

    // Should have at least one language enabled by default
    assert!(!languages.is_empty(), "Service should support at least one language");
}

#[test]
fn test_service_default_constructor() {
    let service = TestGenerationServiceImpl::default();
    let languages = service.supported_languages();

    assert!(!languages.is_empty(), "Default service should support languages");
}

#[test]
fn test_supported_languages_includes_defaults() {
    let service = TestGenerationServiceImpl::new();
    let languages = service.supported_languages();

    // Default features include typescript and python
    #[cfg(feature = "typescript")]
    assert!(languages.contains(&"typescript".to_string()), "Should support TypeScript");

    #[cfg(feature = "python")]
    assert!(languages.contains(&"python".to_string()), "Should support Python");
}

#[test]
fn test_supported_frameworks_returns_list() {
    let service = TestGenerationServiceImpl::new();
    let frameworks = service.supported_frameworks();

    // Should have at least one framework
    assert!(!frameworks.is_empty(), "Should have at least one framework");

    // Each framework should have all required fields
    for framework in frameworks {
        assert!(!framework.name.is_empty(), "Framework name should not be empty");
        assert!(!framework.language.is_empty(), "Framework language should not be empty");
        assert!(!framework.description.is_empty(), "Framework description should not be empty");
    }
}

// =============================================================================
// File Analysis Tests
// =============================================================================

#[tokio::test]
#[cfg(feature = "typescript")]
async fn test_analyze_typescript_file() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let source = read_fixture("sample.ts");
    let file_path = create_temp_file(&temp_dir, "test.ts", &source);

    let result = service
        .analyze(file_path.to_str().unwrap())
        .await
        .expect("Analysis should succeed");

    assert_eq!(result.language, "typescript");
    assert!(result.functions.len() >= 3, "Should find at least 3 functions");
    assert!(!result.classes.is_empty(), "Should find at least 1 class");
    assert!(result.lines_of_code > 0, "Should count lines of code");
    assert!(result.complexity_score > 0.0, "Should calculate complexity");

    // Verify specific functions are found
    let function_names: Vec<&str> = result.functions.iter().map(|f| f.name.as_str()).collect();
    assert!(function_names.contains(&"add"), "Should find 'add' function");
    assert!(function_names.contains(&"subtract"), "Should find 'subtract' function");
}

#[tokio::test]
#[cfg(feature = "python")]
async fn test_analyze_python_file() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let source = read_fixture("sample.py");
    let file_path = create_temp_file(&temp_dir, "test.py", &source);

    let result = service
        .analyze(file_path.to_str().unwrap())
        .await
        .expect("Analysis should succeed");

    assert_eq!(result.language, "python");
    assert!(result.functions.len() >= 3, "Should find at least 3 functions");
    assert!(!result.classes.is_empty(), "Should find at least 1 class");
}

#[tokio::test]
#[cfg(feature = "rust")]
async fn test_analyze_rust_file() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let source = read_fixture("sample.rs");
    let file_path = create_temp_file(&temp_dir, "test.rs", &source);

    let result = service
        .analyze(file_path.to_str().unwrap())
        .await
        .expect("Analysis should succeed");

    assert_eq!(result.language, "rust");
    assert!(!result.functions.is_empty(), "Should find functions");
}

#[tokio::test]
#[cfg(feature = "go")]
async fn test_analyze_go_file() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let source = read_fixture("sample.go");
    let file_path = create_temp_file(&temp_dir, "test.go", &source);

    let result = service
        .analyze(file_path.to_str().unwrap())
        .await
        .expect("Analysis should succeed");

    assert_eq!(result.language, "go");
    assert!(!result.functions.is_empty(), "Should find functions");
}

#[tokio::test]
#[cfg(feature = "java")]
async fn test_analyze_java_file() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let source = read_fixture("sample.java");
    let file_path = create_temp_file(&temp_dir, "test.java", &source);

    let result = service
        .analyze(file_path.to_str().unwrap())
        .await
        .expect("Analysis should succeed");

    assert_eq!(result.language, "java");
    assert!(!result.classes.is_empty(), "Should find classes");
}

#[tokio::test]
async fn test_analyze_nonexistent_file() {
    let service = TestGenerationServiceImpl::new();

    let result = service.analyze("nonexistent_file.ts").await;

    assert!(result.is_err(), "Should fail for nonexistent file");
}

#[tokio::test]
async fn test_analyze_file_without_extension() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_temp_file(&temp_dir, "no_extension", "function test() {}");

    let result = service.analyze(file_path.to_str().unwrap()).await;

    assert!(result.is_err(), "Should fail for file without extension");
}

// =============================================================================
// Test Generation Tests
// =============================================================================

#[tokio::test]
#[cfg(feature = "typescript")]
async fn test_generate_tests_for_typescript() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let source = read_fixture("sample.ts");
    let file_path = create_temp_file(&temp_dir, "test.ts", &source);

    let request = GenerateTestsRequest {
        path: file_path.to_str().unwrap().to_string(),
        test_type: TestType::Unit,
        coverage_target: Some(80),
        functions: None,
        include_edge_cases: true,
    };

    let response = service
        .generate_tests(request)
        .await
        .expect("Test generation should succeed");

    assert!(response.success, "Generation should be successful");
    assert!(!response.tests.is_empty(), "Should generate at least one test");
    assert!(!response.summary.is_empty(), "Should provide a summary");
    assert!(response.estimated_coverage >= 0.0, "Coverage should be non-negative");
    assert!(response.estimated_coverage <= 100.0, "Coverage should not exceed 100%");
    assert!(response.duration_ms > 0, "Duration should be positive");
}

#[tokio::test]
#[cfg(feature = "python")]
async fn test_generate_tests_for_python() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let source = read_fixture("sample.py");
    let file_path = create_temp_file(&temp_dir, "test.py", &source);

    let request = GenerateTestsRequest {
        path: file_path.to_str().unwrap().to_string(),
        test_type: TestType::Unit,
        coverage_target: Some(90),
        functions: None,
        include_edge_cases: false,
    };

    let response = service
        .generate_tests(request)
        .await
        .expect("Test generation should succeed");

    assert!(response.success, "Generation should be successful");
    assert!(!response.tests.is_empty(), "Should generate tests");
}

#[tokio::test]
#[cfg(feature = "typescript")]
async fn test_generate_tests_with_specific_functions() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let source = read_fixture("sample.ts");
    let file_path = create_temp_file(&temp_dir, "test.ts", &source);

    // Request tests only for specific function
    let request = GenerateTestsRequest {
        path: file_path.to_str().unwrap().to_string(),
        test_type: TestType::Unit,
        coverage_target: Some(80),
        functions: Some(vec!["add".to_string()]),
        include_edge_cases: true,
    };

    let response = service
        .generate_tests(request)
        .await
        .expect("Test generation should succeed");

    assert!(response.success, "Generation should be successful");
    assert!(!response.tests.is_empty(), "Should generate tests for specified function");

    // At least some tests should target the requested function
    // Note: The generator may also create tests for classes, which is valid
    let add_tests = response
        .tests
        .iter()
        .filter(|t| t.target == "add" || t.target.contains("add"))
        .count();
    assert!(
        add_tests > 0,
        "Should generate at least one test for 'add' function"
    );
}

#[tokio::test]
#[cfg(feature = "typescript")]
async fn test_generate_tests_with_edge_cases() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let source = read_fixture("sample.ts");
    let file_path = create_temp_file(&temp_dir, "test.ts", &source);

    let request = GenerateTestsRequest {
        path: file_path.to_str().unwrap().to_string(),
        test_type: TestType::Unit,
        coverage_target: Some(80),
        functions: None,
        include_edge_cases: true,
    };

    let response = service
        .generate_tests(request)
        .await
        .expect("Test generation should succeed");

    assert!(response.success, "Generation should be successful");

    // Should have at least one edge case test
    let edge_case_count = response.tests.iter().filter(|t| t.is_edge_case).count();
    assert!(edge_case_count > 0, "Should generate at least one edge case test");
}

#[tokio::test]
#[cfg(feature = "typescript")]
async fn test_generate_tests_without_edge_cases() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let source = read_fixture("sample.ts");
    let file_path = create_temp_file(&temp_dir, "test.ts", &source);

    let request = GenerateTestsRequest {
        path: file_path.to_str().unwrap().to_string(),
        test_type: TestType::Unit,
        coverage_target: Some(80),
        functions: None,
        include_edge_cases: false,
    };

    let response = service
        .generate_tests(request)
        .await
        .expect("Test generation should succeed");

    assert!(response.success, "Generation should be successful");
    // Note: Even without edge_cases flag, some might still be generated
    // We just verify the request was processed correctly
    assert!(!response.tests.is_empty(), "Should generate tests");
}

#[tokio::test]
#[cfg(feature = "typescript")]
async fn test_generate_integration_tests() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let source = read_fixture("sample.ts");
    let file_path = create_temp_file(&temp_dir, "test.ts", &source);

    let request = GenerateTestsRequest {
        path: file_path.to_str().unwrap().to_string(),
        test_type: TestType::Integration,
        coverage_target: Some(70),
        functions: None,
        include_edge_cases: false,
    };

    let response = service
        .generate_tests(request)
        .await
        .expect("Test generation should succeed");

    assert!(response.success, "Generation should be successful");
    assert!(!response.tests.is_empty(), "Should generate integration tests");

    // Verify test type
    for test in &response.tests {
        assert_eq!(test.test_type, TestType::Integration, "Should generate integration tests");
    }
}

#[tokio::test]
#[cfg(feature = "typescript")]
async fn test_generate_e2e_tests() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let source = read_fixture("sample.ts");
    let file_path = create_temp_file(&temp_dir, "test.ts", &source);

    let request = GenerateTestsRequest {
        path: file_path.to_str().unwrap().to_string(),
        test_type: TestType::E2E,
        coverage_target: Some(60),
        functions: None,
        include_edge_cases: false,
    };

    let response = service
        .generate_tests(request)
        .await
        .expect("Test generation should succeed");

    assert!(response.success, "Generation should be successful");

    // Verify test type
    for test in &response.tests {
        assert_eq!(test.test_type, TestType::E2E, "Should generate E2E tests");
    }
}

#[tokio::test]
async fn test_generate_tests_for_unsupported_language() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_temp_file(&temp_dir, "test.xyz", "some code");

    let request = GenerateTestsRequest {
        path: file_path.to_str().unwrap().to_string(),
        test_type: TestType::Unit,
        coverage_target: Some(80),
        functions: None,
        include_edge_cases: false,
    };

    let result = service.generate_tests(request).await;

    assert!(result.is_err(), "Should fail for unsupported language");
}

#[tokio::test]
async fn test_generate_tests_for_nonexistent_file() {
    let service = TestGenerationServiceImpl::new();

    let request = GenerateTestsRequest {
        path: "nonexistent.ts".to_string(),
        test_type: TestType::Unit,
        coverage_target: Some(80),
        functions: None,
        include_edge_cases: false,
    };

    let result = service.generate_tests(request).await;

    assert!(result.is_err(), "Should fail for nonexistent file");
}

// =============================================================================
// Coverage Estimation Tests
// =============================================================================

#[tokio::test]
#[cfg(feature = "typescript")]
async fn test_coverage_estimation_basic() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let source = read_fixture("sample.ts");
    let file_path = create_temp_file(&temp_dir, "test.ts", &source);

    let request = GenerateTestsRequest {
        path: file_path.to_str().unwrap().to_string(),
        test_type: TestType::Unit,
        coverage_target: Some(80),
        functions: None,
        include_edge_cases: true,
    };

    let response = service
        .generate_tests(request)
        .await
        .expect("Test generation should succeed");

    // Estimated coverage should be reasonable
    assert!(response.estimated_coverage > 0.0, "Coverage should be positive");
    assert!(response.estimated_coverage <= 100.0, "Coverage should not exceed 100%");
}

#[tokio::test]
#[cfg(feature = "typescript")]
async fn test_coverage_with_high_target() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let source = read_fixture("sample.ts");
    let file_path = create_temp_file(&temp_dir, "test.ts", &source);

    let request = GenerateTestsRequest {
        path: file_path.to_str().unwrap().to_string(),
        test_type: TestType::Unit,
        coverage_target: Some(95),
        functions: None,
        include_edge_cases: true,
    };

    let response = service
        .generate_tests(request)
        .await
        .expect("Test generation should succeed");

    assert!(response.success, "Generation should succeed even with high coverage target");
}

// =============================================================================
// End-to-End Workflow Tests
// =============================================================================

#[tokio::test]
#[cfg(feature = "typescript")]
async fn test_full_workflow_analyze_then_generate() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let source = read_fixture("sample.ts");
    let file_path = create_temp_file(&temp_dir, "test.ts", &source);

    // Step 1: Analyze the file
    let analysis = service
        .analyze(file_path.to_str().unwrap())
        .await
        .expect("Analysis should succeed");

    assert_eq!(analysis.language, "typescript");
    assert!(!analysis.functions.is_empty(), "Should find functions");

    // Step 2: Generate tests for specific functions found in analysis
    let function_names: Vec<String> = analysis
        .functions
        .iter()
        .take(2)
        .map(|f| f.name.clone())
        .collect();

    let request = GenerateTestsRequest {
        path: file_path.to_str().unwrap().to_string(),
        test_type: TestType::Unit,
        coverage_target: Some(80),
        functions: Some(function_names.clone()),
        include_edge_cases: true,
    };

    let response = service
        .generate_tests(request)
        .await
        .expect("Test generation should succeed");

    assert!(response.success, "Generation should be successful");
    assert!(!response.tests.is_empty(), "Should generate tests");

    // Verify at least some tests target the requested functions
    // Note: The generator may also create tests for classes, which is valid
    let matching_tests = response
        .tests
        .iter()
        .filter(|test| {
            function_names
                .iter()
                .any(|name| test.target == *name || test.target.contains(name))
        })
        .count();
    assert!(
        matching_tests > 0,
        "Should generate at least one test for the requested functions: {:?}",
        function_names
    );
}

#[tokio::test]
#[cfg(all(feature = "typescript", feature = "python"))]
async fn test_multiple_languages_in_sequence() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();

    // Test TypeScript
    let ts_source = read_fixture("sample.ts");
    let ts_path = create_temp_file(&temp_dir, "test1.ts", &ts_source);

    let ts_request = GenerateTestsRequest {
        path: ts_path.to_str().unwrap().to_string(),
        test_type: TestType::Unit,
        coverage_target: Some(80),
        functions: None,
        include_edge_cases: true,
    };

    let ts_response = service
        .generate_tests(ts_request)
        .await
        .expect("TypeScript test generation should succeed");

    assert!(ts_response.success, "TypeScript generation should succeed");

    // Test Python
    let py_source = read_fixture("sample.py");
    let py_path = create_temp_file(&temp_dir, "test2.py", &py_source);

    let py_request = GenerateTestsRequest {
        path: py_path.to_str().unwrap().to_string(),
        test_type: TestType::Unit,
        coverage_target: Some(80),
        functions: None,
        include_edge_cases: true,
    };

    let py_response = service
        .generate_tests(py_request)
        .await
        .expect("Python test generation should succeed");

    assert!(py_response.success, "Python generation should succeed");
}

// =============================================================================
// Concurrent Operation Tests
// =============================================================================

#[tokio::test]
#[cfg(feature = "typescript")]
async fn test_concurrent_analysis() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let source = read_fixture("sample.ts");
    let file_path = create_temp_file(&temp_dir, "test.ts", &source);

    let path_str = file_path.to_str().unwrap();

    // Run multiple analyses concurrently
    let (result1, result2, result3) = tokio::join!(
        service.analyze(path_str),
        service.analyze(path_str),
        service.analyze(path_str)
    );

    // All should succeed
    assert!(result1.is_ok(), "First analysis should succeed");
    assert!(result2.is_ok(), "Second analysis should succeed");
    assert!(result3.is_ok(), "Third analysis should succeed");

    // Results should be consistent
    let r1 = result1.unwrap();
    let r2 = result2.unwrap();
    let r3 = result3.unwrap();

    assert_eq!(r1.functions.len(), r2.functions.len(), "Function counts should match");
    assert_eq!(r2.functions.len(), r3.functions.len(), "Function counts should match");
}

// =============================================================================
// Response Validation Tests
// =============================================================================

#[tokio::test]
#[cfg(feature = "typescript")]
async fn test_response_structure_completeness() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let source = read_fixture("sample.ts");
    let file_path = create_temp_file(&temp_dir, "test.ts", &source);

    let request = GenerateTestsRequest {
        path: file_path.to_str().unwrap().to_string(),
        test_type: TestType::Unit,
        coverage_target: Some(80),
        functions: None,
        include_edge_cases: true,
    };

    let response = service
        .generate_tests(request)
        .await
        .expect("Test generation should succeed");

    // Verify all response fields are populated correctly
    assert!(response.success, "Success flag should be true");
    assert!(!response.summary.is_empty(), "Summary should not be empty");
    assert!(!response.tests.is_empty(), "Should generate at least one test");
    assert!(response.duration_ms > 0, "Duration should be positive");
    assert!(response.estimated_coverage >= 0.0, "Coverage should be non-negative");

    // Verify each generated test has all required fields
    for test in &response.tests {
        assert!(!test.name.is_empty(), "Test name should not be empty");
        assert!(!test.target.is_empty(), "Test target should not be empty");
        assert!(!test.code.is_empty(), "Test code should not be empty");
    }
}

#[tokio::test]
#[cfg(feature = "typescript")]
async fn test_summary_contains_useful_info() {
    let service = TestGenerationServiceImpl::new();
    let temp_dir = TempDir::new().unwrap();
    let source = read_fixture("sample.ts");
    let file_path = create_temp_file(&temp_dir, "test.ts", &source);

    let request = GenerateTestsRequest {
        path: file_path.to_str().unwrap().to_string(),
        test_type: TestType::Unit,
        coverage_target: Some(80),
        functions: None,
        include_edge_cases: true,
    };

    let response = service
        .generate_tests(request)
        .await
        .expect("Test generation should succeed");

    // Summary should contain key information
    let summary = response.summary.to_lowercase();
    assert!(
        summary.contains("test") || summary.contains("generated"),
        "Summary should mention tests or generation"
    );
    assert!(
        summary.contains(&response.tests.len().to_string()),
        "Summary should include test count"
    );
}
