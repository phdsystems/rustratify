//! Test Runner - SEA Pattern Facade
//!
//! Provides test execution capabilities for various frameworks (Playwright, Cypress, etc.)

// Re-export public types from common
pub use testrunner_common::{
    TestConfig, TestOutput, TestResult, TestRunStatus,
    DetectionResult, TestFile, TestEvent, TestRunnerError,
};

// Re-export API traits
pub use testrunner_api::{TestExecutor, TestDetector, TestEventStream};

// Re-export SPI for implementors
pub use testrunner_spi::TestRunnerProvider;

// Convenience function to create default executor
use testrunner_core::executor::DefaultTestExecutor;
use testrunner_core::registry::ProviderRegistry;
use testrunner_core::playwright::PlaywrightProvider;

pub fn create_executor() -> impl TestExecutor {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    DefaultTestExecutor::new(registry)
}
