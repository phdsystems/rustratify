//! # pbx-api
//!
//! Consumer-facing API layer for the swe-pbx telephony framework.
//!
//! This crate defines the service traits and consumer models used
//! by applications integrating with the PBX system. It serves as
//! layer L2 in the Stratified Encapsulation Architecture (SEA) pattern.
//!
//! ## Contents
//!
//! - **traits**: `PbxService` and `IvrService` traits
//! - **models**: Consumer-facing types (CallRequest, IvrMenu, etc.)
//! - **errors**: Consumer error types
//!
//! ## Usage
//!
//! This crate is not meant to be used directly by consumers.
//! Instead, use the `swe-pbx` facade crate which re-exports
//! the public API.

pub mod errors;
pub mod models;
pub mod traits;

// Re-export SPI types that consumers need
pub use pbx_spi::{
    AudioSource, CallDirection, CallId, CallInfo, CallState, ChannelId, DtmfInputConfig,
    DtmfSequence, DtmfTone, HangupReason, PbxEvent,
};

// Re-export API types
pub use errors::{IvrError, IvrResult, PbxError, PbxResult};
pub use models::{
    AudioPrompt, CallHandle, CallRequest, CallSummary, InputConfig, IvrAction, IvrFlow, IvrMenu,
    IvrOption, IvrResult as IvrFlowResult, IvrSelection,
};
pub use traits::{IvrMenuBuilder, IvrService, PbxService};
