//! # Rustratify
//!
//! **Rustratify** (Rust + Stratify) is a framework for building modular Rust applications
//! using the Stratified Encapsulation Architecture (SEA) pattern.
//!
//! ## Overview
//!
//! SEA is a 5-layer architectural pattern that provides:
//! - **Consumer isolation**: External consumers only see the facade
//! - **Provider extensibility**: New implementations via SPI traits
//! - **API stability**: Internal refactoring without breaking changes
//! - **Compile-time enforcement**: Dependency rules enforced by Rust's module system
//!
//! ## Layer Structure
//!
//! ```text
//! L5: Facade  - Consumer entry point (ONLY externally visible)
//! L4: Core    - Implementation (exports nothing directly)
//! L3: API     - Consumer contracts (async streams, traits)
//! L2: SPI     - Extension points (provider interfaces)
//! L1: Common  - Foundation (DTOs, models, errors)
//! ```
//!
//! ## Quick Start
//!
//! ```rust,ignore
//! use rustratify::prelude::*;
//!
//! // Define a provider trait (L2: SPI)
//! #[async_trait]
//! pub trait MyProvider: Provider {
//!     async fn process(&self, input: &str) -> Result<String, ProviderError>;
//! }
//!
//! // Create a registry and executor (L4: Core)
//! let mut registry = Registry::new();
//! registry.register(Box::new(MyDefaultProvider::new()));
//!
//! // Use async streams for events (L3: API)
//! let (run_id, stream) = executor.run(config).await?;
//! ```
//!
//! ## Features
//!
//! - Generic `Provider` trait for extension points
//! - Type-safe `Registry` for provider management
//! - Async stream utilities for event-driven APIs
//! - Error types following SEA conventions

#![warn(missing_docs)]
#![warn(clippy::missing_errors_doc)]
#![warn(clippy::missing_panics_doc)]
#![deny(unsafe_code)]

// L2: SPI (Service Provider Interface)
mod spi;

// L3: API (Consumer contracts)
mod api;

// L4: Core (Implementation - NOT directly exposed)
mod core;

// L5: Facade - Re-export public API from core
pub use core::{
    // Errors (SEA-specific)
    ProviderError,
    ProviderResult,
    RegistryError,
    RegistryResult,
    RustratifyError,
    RustratifyResult,
    // Registry (SEA-specific)
    Registry,
    RegistryBuilder,
    // Testing Utilities (TODO: evaluate moving to rustboot-testing)
    MockProvider,
    MockProviderBuilder,
    TestRegistryBuilder,
};

// Configuration from Rustboot (Loader pattern)
#[cfg(feature = "config")]
pub use dev_engineeringlabs_rustboot_config::{
    ConfigLoader,
    ConfigError,
    ConfigResult,
    Mergeable,
    EnvSource, 
    FileSource,
};

// Stream utilities from Rustboot
pub use dev_engineeringlabs_rustboot_streams::{
    EventSender,
    EventStream,
    EventStreamExt,
    StreamBuilder,
    create_stream,
};

// SPI - SEA-specific provider traits
pub use spi::{
    // Phase 2 - Provider Extensions
    AsyncProvider,
    AsyncProviderExt,
    CloneableAsyncProvider,
    HealthStatus,
    LifecycleEvent,
    ProviderLifecycle,
    // Original SPI types
    CloneableProvider,
    Provider,
    ProviderExt,
};

// Macros for reducing boilerplate
pub use rustratify_macros::{session_id, AgentService, Provider as DeriveProvider};

// Session management (optional, requires "session" feature)
#[cfg(feature = "session")]
pub use dev_engineeringlabs_rustboot_session::{
    SessionId, SessionManager, SessionStore, SessionData, SessionConfig,
    MemorySessionStore, SessionError, SessionResult, SessionContext,
    SessionMiddleware, SameSite,
};

/// Prelude module for convenient imports.
pub mod prelude;
