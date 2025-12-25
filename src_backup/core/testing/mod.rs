//! Testing utilities (L4: Core).
//!
//! Test doubles, mocks, and helper utilities for testing.

pub mod fixtures;
pub mod mock_provider;
pub mod test_registry;

// Re-export main types
pub use mock_provider::{MockProvider, MockProviderBuilder};
pub use test_registry::TestRegistryBuilder;
