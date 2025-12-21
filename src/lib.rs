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
    // Configuration
    Config,
    ConfigBuilder,
    DefaultConfig,
    FileConfig,
    MergeableConfig,
    // Errors
    ProviderError,
    ProviderResult,
    RegistryError,
    RegistryResult,
    RustratifyError,
    RustratifyResult,
    // Registry
    Registry,
    RegistryBuilder,
    // Stream utilities
    EventSender,
    EventStream,
    EventStreamExt,
    StreamBuilder,
    create_stream,
    // Validation (Phase 1)
    EmailValidator,
    LengthValidator,
    NotEmptyValidator,
    NumericValidationBuilder,
    RangeValidator,
    RequiredValidator,
    StringValidationBuilder,
    Validate,
    ValidationBuilder,
    ValidationError,
    ValidationErrors,
    ValidationResult,
    Validator,
    // Middleware (Phase 1)
    LoggingMiddleware,
    MetricsMiddleware,
    Middleware,
    MiddlewareError,
    MiddlewareResult,
    Pipeline,
    TimingMiddleware,
    // Observability (Phase 1)
    Counter,
    Gauge,
    InMemoryMetrics,
    Level,
    Logger,
    Metrics,
    Span,
    TraceContext,
    TracingLogger,
    // Testing Utilities (Phase 3)
    MockProvider,
    MockProviderBuilder,
    TestRegistryBuilder,
    // Caching (Phase 4)
    Cache,
    CacheError,
    CacheResult,
    InMemoryCache,
    // Dependency Injection (Phase 4)
    Container,
    Injectable,
    // State Machine (Phase 4)
    StateMachine,
    StateMachineError,
    StateMachineResult,
    // Database (Phase 5)
    Database,
    DatabaseError,
    DatabaseResult,
    Repository,
    Row,
    Transaction,
    Value,
    // HTTP Client (Phase 5)
    HttpClient,
    HttpError,
    HttpResult,
    Method,
    Request,
    Response,
    // Messaging (Phase 5)
    InMemoryBus,
    Message,
    MessageStream,
    MessagingError,
    MessagingResult,
    Publisher,
    Subscriber,
};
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

/// Prelude module for convenient imports.
pub mod prelude;
