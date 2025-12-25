use std::path::Path;
use rustratify::Registry;
use testrunner_spi::{TestRunnerProvider, DetectionResult, TestFile, TestRunnerError};

/// Type alias for test runner provider registry using rustratify::Registry
pub type ProviderRegistry = Registry<dyn TestRunnerProvider>;

/// Extension trait for ProviderRegistry with test-runner specific methods
#[allow(async_fn_in_trait)]
pub trait ProviderRegistryExt {
    /// Find a provider that supports the given project path
    fn find_provider(&self, project_path: &Path) -> Option<&dyn TestRunnerProvider>;

    /// Detect test framework in the project
    async fn detect(&self, project_path: &Path) -> Result<DetectionResult, TestRunnerError>;

    /// List test files in the project
    async fn list_tests(&self, project_path: &Path) -> Result<Vec<TestFile>, TestRunnerError>;
}

impl ProviderRegistryExt for ProviderRegistry {
    fn find_provider(&self, project_path: &Path) -> Option<&dyn TestRunnerProvider> {
        self.find_by_path(project_path)
    }

    async fn detect(&self, project_path: &Path) -> Result<DetectionResult, TestRunnerError> {
        if let Some(provider) = self.find_provider(project_path) {
            provider.detect(project_path).await
        } else {
            Err(TestRunnerError::NotDetected)
        }
    }

    async fn list_tests(&self, project_path: &Path) -> Result<Vec<TestFile>, TestRunnerError> {
        if let Some(provider) = self.find_provider(project_path) {
            provider.list_tests(project_path).await
        } else {
            Err(TestRunnerError::NotDetected)
        }
    }
}
