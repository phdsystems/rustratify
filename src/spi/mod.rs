//! L2: SPI - Service Provider Interface (extension points).
//!
//! This layer defines the provider trait that enables extensibility.
//! Depends on: L1 (common)

pub mod async_provider;
pub mod lifecycle;
pub mod provider;

// Re-export public types
pub use async_provider::{AsyncProvider, AsyncProviderExt, CloneableAsyncProvider};
pub use lifecycle::{HealthStatus, LifecycleEvent, ProviderLifecycle};
pub use provider::{CloneableProvider, Provider, ProviderExt};
