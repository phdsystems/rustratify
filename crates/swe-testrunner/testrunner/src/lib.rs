//! Test Runner - SEA Pattern Facade
//!
//! Provides test execution capabilities for various frameworks (Playwright, Cypress, etc.)
//! following the SEA (Structured Extension Architecture) pattern.
//!
//! This facade crate provides a simple entry point for consumers by re-exporting
//! all necessary types and providing convenience functions.

// Re-export API types and traits (which themselves re-export from SPI)
pub use testrunner_api::{
    DetectionResult, TestConfig, TestDetector, TestEvent, TestEventStream, TestExecutor, TestFile,
    TestOutput, TestResult, TestRunStatus, TestRunnerError, TestRunnerProvider,
};

// Re-export core implementations
pub use testrunner_core::{DefaultTestExecutor, PlaywrightProvider, ProviderRegistry};

/// Convenience function to create a default test executor with Playwright support
///
/// # Returns
/// A configured TestExecutor instance ready to run Playwright tests
///
/// # Example
/// ```no_run
/// use swe_testrunner::create_executor;
///
/// let executor = create_executor();
/// ```
pub fn create_executor() -> impl TestExecutor {
    let mut registry = ProviderRegistry::new();
    registry.register(Box::new(PlaywrightProvider::new()));
    DefaultTestExecutor::new(registry)
}
