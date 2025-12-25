use async_trait::async_trait;
use rustratify::Provider;
use std::any::Any;
use std::path::{Path, PathBuf};
use testrunner_spi::{DetectionResult, TestFile, TestRunnerError, TestRunnerProvider};
use walkdir::WalkDir;

/// Playwright test framework provider
#[derive(Debug)]
pub struct PlaywrightProvider;

impl PlaywrightProvider {
    pub fn new() -> Self {
        Self
    }

    /// Check if package.json contains @playwright/test dependency
    fn has_playwright_dependency(&self, project_path: &Path) -> bool {
        let package_json_path = project_path.join("package.json");
        if !package_json_path.exists() {
            return false;
        }

        if let Ok(content) = std::fs::read_to_string(&package_json_path) {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
                // Check devDependencies
                if let Some(dev_deps) = json.get("devDependencies") {
                    if dev_deps.get("@playwright/test").is_some() {
                        return true;
                    }
                }
                // Check dependencies
                if let Some(deps) = json.get("dependencies") {
                    if deps.get("@playwright/test").is_some() {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Find playwright config file
    fn find_config(&self, project_path: &Path) -> Option<PathBuf> {
        let config_names = [
            "playwright.config.ts",
            "playwright.config.js",
            "playwright.config.mjs",
        ];

        for name in &config_names {
            let config_path = project_path.join(name);
            if config_path.exists() {
                return Some(config_path);
            }
        }
        None
    }
}

/// Implement rustratify::Provider for registry integration
impl Provider for PlaywrightProvider {
    fn name(&self) -> &str {
        "playwright"
    }

    fn extensions(&self) -> &[&str] {
        &[".spec.ts", ".spec.js", ".test.ts", ".test.js"]
    }

    fn supports_path(&self, path: &Path) -> bool {
        self.has_playwright_dependency(path) || self.find_config(path).is_some()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Test-runner specific async methods
#[async_trait]
impl TestRunnerProvider for PlaywrightProvider {
    async fn detect(&self, project_path: &Path) -> Result<DetectionResult, TestRunnerError> {
        let has_dependency = self.has_playwright_dependency(project_path);
        let config_path = self.find_config(project_path);

        let is_configured = has_dependency || config_path.is_some();

        Ok(DetectionResult {
            is_configured,
            config_path,
            version: None, // Could be extracted from package.json if needed
        })
    }

    async fn list_tests(&self, project_path: &Path) -> Result<Vec<TestFile>, TestRunnerError> {
        let mut test_files = Vec::new();
        let extensions = self.extensions();

        for entry in WalkDir::new(project_path)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();
            if path.is_file() {
                if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
                    if extensions.iter().any(|ext| file_name.ends_with(ext)) {
                        let relative_path = path.strip_prefix(project_path)
                            .unwrap_or(path)
                            .to_path_buf();

                        test_files.push(TestFile {
                            path: path.to_path_buf(),
                            relative_path,
                            framework: self.name().to_string(),
                        });
                    }
                }
            }
        }

        Ok(test_files)
    }
}

impl Default for PlaywrightProvider {
    fn default() -> Self {
        Self::new()
    }
}
