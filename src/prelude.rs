//! Prelude module for convenient imports.
//!
//! Convenience re-exports for common types and traits.
//!
//! This module provides a convenient way to import commonly used types:
//!
//! ```rust
//! use rustratify::prelude::*;
//! ```

// Common (L1) - Config types
    #[cfg(feature = "config")]
    pub use crate::{
        ConfigLoader, ConfigError, ConfigResult, Mergeable,
        EnvSource, FileSource
    };

    // Re-export from crate root
    pub use crate::{
    // Common (L1) - Non-config
    ProviderError, ProviderResult, RegistryError, RegistryResult,
    RustratifyError, RustratifyResult,
    
    // SPI (L2)
    Provider, ProviderExt, CloneableProvider,
    
    // API (L3)
    EventStream, EventSender, EventStreamExt, StreamBuilder, create_stream,
    
    // Core (L4 - through facade)
    Registry, RegistryBuilder,
};

// Re-export async-trait for convenience
pub use async_trait::async_trait;
