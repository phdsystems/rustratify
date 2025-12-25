use std::path::PathBuf;
use testrunner_core::PlaywrightProvider;
use testrunner_spi::{RustratifyProvider, TestRunnerProvider};

fn get_fixture_path(fixture_name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(fixture_name)
}

#[tokio::test]
async fn test_playwright_provider_supports_returns_true() {
    let provider = PlaywrightProvider::new();
    let project_path = get_fixture_path("playwright-project");

    assert!(
        provider.supports_path(&project_path),
        "PlaywrightProvider should support project with playwright dependency"
    );
}

#[tokio::test]
async fn test_playwright_provider_supports_returns_false() {
    let provider = PlaywrightProvider::new();
    let project_path = get_fixture_path("no-tests-project");

    assert!(
        !provider.supports_path(&project_path),
        "PlaywrightProvider should not support project without playwright dependency"
    );
}

#[tokio::test]
async fn test_playwright_provider_name_returns_playwright() {
    let provider = PlaywrightProvider::new();
    assert_eq!(provider.name(), "playwright");
}

#[tokio::test]
async fn test_playwright_provider_extensions_returns_correct_values() {
    let provider = PlaywrightProvider::new();
    let extensions = provider.extensions();

    assert!(extensions.contains(&".spec.ts"));
    assert!(extensions.contains(&".spec.js"));
    assert!(extensions.contains(&".test.ts"));
    assert!(extensions.contains(&".test.js"));
    assert_eq!(extensions.len(), 4);
}

#[tokio::test]
async fn test_playwright_provider_detect_finds_config() {
    let provider = PlaywrightProvider::new();
    let project_path = get_fixture_path("playwright-project");

    let result = provider.detect(&project_path).await;
    assert!(result.is_ok());

    let detection = result.unwrap();
    assert!(detection.is_configured);
    assert!(detection.config_path.is_some());
    
    let config_path = detection.config_path.unwrap();
    assert!(config_path.ends_with("playwright.config.ts"));
}

#[tokio::test]
async fn test_playwright_provider_detect_returns_not_configured() {
    let provider = PlaywrightProvider::new();
    let project_path = get_fixture_path("no-tests-project");

    let result = provider.detect(&project_path).await;
    assert!(result.is_ok());

    let detection = result.unwrap();
    assert!(!detection.is_configured);
    assert!(detection.config_path.is_none());
}

#[tokio::test]
async fn test_playwright_provider_list_tests_finds_spec_files() {
    let provider = PlaywrightProvider::new();
    let project_path = get_fixture_path("playwright-project");

    let result = provider.list_tests(&project_path).await;
    assert!(result.is_ok());

    let test_files = result.unwrap();
    assert!(!test_files.is_empty());

    // Should find example.spec.ts
    let has_spec_file = test_files
        .iter()
        .any(|f| f.relative_path.to_string_lossy().contains("example.spec.ts"));
    assert!(has_spec_file, "Should find example.spec.ts in test files");

    // Verify framework is set correctly
    for test_file in &test_files {
        assert_eq!(test_file.framework, "playwright");
    }
}

#[tokio::test]
async fn test_playwright_provider_list_tests_returns_empty_for_no_tests() {
    let provider = PlaywrightProvider::new();
    let project_path = get_fixture_path("no-tests-project");

    let result = provider.list_tests(&project_path).await;
    assert!(result.is_ok());

    let test_files = result.unwrap();
    assert!(test_files.is_empty(), "Should return empty list for project with no test files");
}

#[tokio::test]
async fn test_playwright_provider_supports_with_config_only() {
    use std::fs;
    use tempfile::tempdir;

    let temp_dir = tempdir().unwrap();
    let project_path = temp_dir.path();

    // Create only a playwright.config.ts file (no package.json)
    let config_content = r#"
import { defineConfig } from '@playwright/test';
export default defineConfig({});
"#;
    fs::write(project_path.join("playwright.config.ts"), config_content).unwrap();

    let provider = PlaywrightProvider::new();

    // Should support project with config file even without package.json
    assert!(
        provider.supports_path(project_path),
        "Should support project with playwright.config.ts"
    );
}

#[tokio::test]
async fn test_playwright_provider_supports_with_package_json_only() {
    use std::fs;
    use tempfile::tempdir;

    let temp_dir = tempdir().unwrap();
    let project_path = temp_dir.path();

    // Create only package.json (no config file)
    let package_json = r#"
{
  "devDependencies": {
    "@playwright/test": "^1.40.0"
  }
}
"#;
    fs::write(project_path.join("package.json"), package_json).unwrap();

    let provider = PlaywrightProvider::new();

    // Should support project with dependency in package.json
    assert!(
        provider.supports_path(project_path),
        "Should support project with @playwright/test dependency"
    );
}

#[tokio::test]
async fn test_playwright_provider_detect_with_js_config() {
    use std::fs;
    use tempfile::tempdir;

    let temp_dir = tempdir().unwrap();
    let project_path = temp_dir.path();

    // Create playwright.config.js instead of .ts
    let config_content = "module.exports = {};";
    fs::write(project_path.join("playwright.config.js"), config_content).unwrap();

    let provider = PlaywrightProvider::new();
    let result = provider.detect(&project_path).await;

    assert!(result.is_ok());
    let detection = result.unwrap();
    assert!(detection.is_configured, "Should detect .js config file");
    assert!(detection.config_path.is_some());

    let config_path = detection.config_path.unwrap();
    assert!(config_path.ends_with("playwright.config.js"));
}

#[tokio::test]
async fn test_playwright_provider_detect_with_mjs_config() {
    use std::fs;
    use tempfile::tempdir;

    let temp_dir = tempdir().unwrap();
    let project_path = temp_dir.path();

    // Create playwright.config.mjs
    let config_content = "export default {};";
    fs::write(project_path.join("playwright.config.mjs"), config_content).unwrap();

    let provider = PlaywrightProvider::new();
    let result = provider.detect(&project_path).await;

    assert!(result.is_ok());
    let detection = result.unwrap();
    assert!(detection.is_configured, "Should detect .mjs config file");
    assert!(detection.config_path.is_some());

    let config_path = detection.config_path.unwrap();
    assert!(config_path.ends_with("playwright.config.mjs"));
}

#[tokio::test]
async fn test_playwright_provider_as_any_cast() {
    let provider = PlaywrightProvider::new();

    // Test that as_any works correctly for downcasting
    let any_ref = provider.as_any();
    assert!(
        any_ref.downcast_ref::<PlaywrightProvider>().is_some(),
        "Should be able to downcast to PlaywrightProvider"
    );
}

#[tokio::test]
async fn test_playwright_provider_list_tests_with_nested_directories() {
    use std::fs;
    use tempfile::tempdir;

    let temp_dir = tempdir().unwrap();
    let project_path = temp_dir.path();

    // Create nested test structure
    fs::create_dir_all(project_path.join("tests/unit")).unwrap();
    fs::create_dir_all(project_path.join("tests/integration")).unwrap();

    fs::write(project_path.join("tests/unit/auth.spec.ts"), "test('auth', () => {});").unwrap();
    fs::write(project_path.join("tests/integration/e2e.spec.ts"), "test('e2e', () => {});").unwrap();
    fs::write(project_path.join("tests/home.test.js"), "test('home', () => {});").unwrap();

    let provider = PlaywrightProvider::new();
    let result = provider.list_tests(&project_path).await;

    assert!(result.is_ok());
    let test_files = result.unwrap();

    // Should find all test files in nested directories
    assert_eq!(test_files.len(), 3, "Should find all 3 test files");

    let paths: Vec<_> = test_files.iter()
        .map(|f| f.relative_path.to_string_lossy().to_string())
        .collect();

    assert!(paths.iter().any(|p| p.contains("auth.spec.ts")));
    assert!(paths.iter().any(|p| p.contains("e2e.spec.ts")));
    assert!(paths.iter().any(|p| p.contains("home.test.js")));
}
