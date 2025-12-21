//! Prelude module for convenient imports.
//!
//! Convenience re-exports for common types and traits.
//!
//! This module provides a convenient way to import commonly used types:
//!
//! ```rust
//! use rustratify::prelude::*;
//! ```

// Re-export from crate root (which gets them from the layers)
pub use crate::{
    // Common (L1)
    Config, ConfigBuilder, FileConfig, MergeableConfig,
    ProviderError, ProviderResult, RegistryError, RegistryResult,
    RustratifyError, RustratifyResult,
    
    // SPI (L2)
    Provider, ProviderExt, CloneableProvider,
    
    // API (L3)
    EventStream, EventSender, EventStreamExt, StreamBuilder, create_stream,
    
    // Core (L4 - through facade)
    Registry, RegistryBuilder, DefaultConfig,
};

// Re-export async-trait for convenience
pub use async_trait::async_trait;
