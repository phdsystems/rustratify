//! L2: SPI - Service Provider Interface (extension points).
//!
//! This layer defines extension point TRAITS only.
//! Concrete implementations belong in L4 Core.
//! Depends ONLY on: L1 (common)

pub mod async_provider;
pub mod file_processor;
pub mod lifecycle;
pub mod provider;

// Re-export public trait types
pub use async_provider::{AsyncProvider, AsyncProviderExt, CloneableAsyncProvider};
pub use file_processor::FileProcessor;
pub use lifecycle::{HealthStatus, LifecycleEvent, ProviderLifecycle};
pub use provider::{CloneableProvider, Provider, ProviderExt};
