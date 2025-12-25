//! Test Runner Core - Implementation of test execution and detection

pub mod executor;
pub mod playwright;
pub mod registry;

// Re-export key types
pub use executor::DefaultTestExecutor;
pub use playwright::PlaywrightProvider;
pub use registry::{ProviderRegistry, ProviderRegistryExt};
