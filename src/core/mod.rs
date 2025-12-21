//! L4: Core - Implementation layer (NOT directly exposed to consumers).
//!
//! This layer contains all implementations: concrete types, utilities, functions.
//! Depends on: L1 (common), L2 (spi), L3 (api)
//!
//! IMPORTANT: While this module's items are `pub` (to allow re-export from the facade),
//! the module itself should NOT be exposed directly to external consumers.
//! All access should go through lib.rs (L5: Facade).

pub mod caching;
pub mod config;
pub mod database;
pub mod di;
pub mod error;
pub mod http;
pub mod messaging;
pub mod middleware;
pub mod observability;
pub mod registry;
pub mod state_machine;
pub mod stream;
pub mod testing;
pub mod validation;

// Public re-exports (for facade to re-export)
pub use caching::{Cache, CacheError, CacheResult, InMemoryCache};
pub use config::{Config, ConfigBuilder, DefaultConfig, FileConfig, MergeableConfig};
pub use database::{Database, DatabaseError, DatabaseResult, Repository, Row, Transaction, Value};
pub use di::{Container, Injectable};
pub use error::{ProviderError, ProviderResult, RegistryError, RegistryResult, RustratifyError, RustratifyResult};
pub use http::{HttpClient, HttpError, HttpResult, Method, Request, Response};
pub use messaging::{InMemoryBus, Message, MessageStream, MessagingError, MessagingResult, Publisher, Subscriber};
pub use middleware::{
    LoggingMiddleware, MetricsMiddleware, Middleware, MiddlewareError, MiddlewareResult,
    Pipeline, TimingMiddleware,
};
pub use observability::{
    Counter, Gauge, InMemoryMetrics, Level, Logger, Metrics, Span, TraceContext, TracingLogger,
};
pub use registry::{Registry, RegistryBuilder};
pub use state_machine::{StateMachine, StateMachineError, StateMachineResult};
pub use stream::{create_stream, EventSender, EventStream, EventStreamExt, StreamBuilder};
pub use testing::{MockProvider, MockProviderBuilder, TestRegistryBuilder};
pub use validation::{
    EmailValidator, LengthValidator, NotEmptyValidator, NumericValidationBuilder, RangeValidator,
    RequiredValidator, StringValidationBuilder, Validate, ValidationBuilder, ValidationError,
    ValidationErrors, ValidationResult, Validator,
};
