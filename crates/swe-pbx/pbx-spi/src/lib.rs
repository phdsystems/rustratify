//! # pbx-spi
//!
//! Service Provider Interface for the swe-pbx telephony framework.
//!
//! This crate defines the core types, traits, and errors used across
//! the PBX system. It serves as the foundation layer (L1) in the
//! Stratified Encapsulation Architecture (SEA) pattern.
//!
//! ## Contents
//!
//! - **models**: Core types (CallId, DtmfTone, CallState, etc.)
//! - **errors**: Provider-level error types
//! - **config**: Provider configuration structures
//! - **events**: Real-time PBX event types
//! - **traits**: `PbxProvider` trait for backend implementations
//! - **macros**: Helper macros for provider implementations
//!
//! ## Usage
//!
//! This crate is not meant to be used directly by consumers.
//! Instead, use the `swe-pbx` facade crate which re-exports
//! the public API.
//!
//! Provider implementors should depend on this crate to implement
//! the `PbxProvider` trait.

pub mod config;
pub mod errors;
pub mod events;
#[macro_use]
pub mod macros;
pub mod models;
pub mod traits;

// Re-exports for convenience
pub use config::{
    AsteriskAmiConfig, AsteriskAriConfig, AsteriskConfig, ConfigError, CustomSipConfig, IvrConfig,
    ProviderConfig, SecurityWarning, SipTransport, TwilioConfig, Validatable,
};
pub use errors::{ProviderError, ProviderResult};
pub use events::{EventMetadata, PbxEvent, TimestampedEvent};
pub use models::{
    AudioSource, CallDirection, CallId, CallInfo, CallState, ChannelId, DtmfInputConfig,
    DtmfSequence, DtmfTone, ExtensionId, HangupReason,
};
pub use traits::{HealthStatus, PbxProvider, PbxProviderExt, ProviderHealth};

// Re-export RetryableError trait from rustboot-error
pub use rustboot_error::RetryableError;
