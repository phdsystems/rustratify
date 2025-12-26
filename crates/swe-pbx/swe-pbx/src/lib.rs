//! # swe-pbx
//!
//! PBX/Telephony integration framework for SWE Lab Operations.
//!
//! This crate provides a unified interface for telephony operations including:
//! - Call management (originate, answer, transfer, hangup)
//! - IVR (Interactive Voice Response) menus
//! - DTMF (Dual-Tone Multi-Frequency) handling
//! - Multi-provider support (Asterisk, Twilio, Custom SIP)
//!
//! ## Quick Start
//!
//! ```ignore
//! use swe_pbx::{PbxService, MockProvider, DefaultPbxService, IvrEngine};
//! use std::sync::Arc;
//!
//! // Create provider and service
//! let provider = Arc::new(MockProvider::new());
//! let ivr = Arc::new(IvrEngine::new(provider.clone()));
//! let service = DefaultPbxService::new(ivr);
//!
//! // Register provider and connect
//! service.register_provider(provider).await;
//! service.connect_all().await?;
//!
//! // Make a call
//! let request = CallRequest::new("+15551234567").from("+15559876543");
//! let handle = service.make_call(request).await?;
//!
//! // Run IVR menu
//! let menu = IvrMenuBuilder::new()
//!     .id("main")
//!     .prompt("Press 1 for sales, 2 for support")
//!     .option('1', "Sales", IvrAction::Transfer("sales@lab"))
//!     .option('2', "Support", IvrAction::Transfer("support@lab"))
//!     .build();
//!
//! let flow = IvrFlow {
//!     id: "welcome".to_string(),
//!     entry_menu: "main".to_string(),
//!     menus: vec![menu],
//! };
//!
//! let result = service.run_ivr(&handle.call_id, flow).await?;
//! ```
//!
//! ## Features
//!
//! - `asterisk` - Enable Asterisk AMI/ARI provider
//! - `twilio` - Enable Twilio REST/TwiML provider
//! - `all-providers` - Enable all provider implementations
//!
//! ## Architecture
//!
//! This crate follows the Stratified Encapsulation Architecture (SEA) pattern:
//!
//! - **pbx-spi**: Core types, traits, and errors
//! - **pbx-api**: Consumer-facing service traits
//! - **pbx-core**: Implementations and providers
//! - **swe-pbx**: Public facade (this crate)

// Re-export from SPI layer
pub use pbx_spi::{
    // Config types
    AsteriskAmiConfig,
    AsteriskAriConfig,
    AsteriskConfig,
    CustomSipConfig,
    IvrConfig,
    ProviderConfig,
    SipTransport,
    TwilioConfig,
    // Error types
    ProviderError,
    ProviderResult,
    // Event types
    EventMetadata,
    PbxEvent,
    TimestampedEvent,
    // Model types
    AudioSource,
    CallDirection,
    CallId,
    CallInfo,
    CallState,
    ChannelId,
    DtmfInputConfig,
    DtmfSequence,
    DtmfTone,
    ExtensionId,
    HangupReason,
    // Provider traits
    HealthStatus,
    PbxProvider,
    PbxProviderExt,
    ProviderHealth,
};

// Re-export from API layer
pub use pbx_api::{
    // Error types
    IvrError,
    IvrResult,
    PbxError,
    PbxResult,
    // Model types
    AudioPrompt,
    CallHandle,
    CallRequest,
    CallSummary,
    InputConfig,
    IvrAction,
    IvrFlow,
    IvrFlowResult,
    IvrMenu,
    IvrOption,
    IvrSelection,
    // Service traits
    IvrMenuBuilder,
    IvrService,
    PbxService,
};

// Re-export from Core layer
pub use pbx_core::{
    // IVR
    IvrEngine,
    MenuRunner,
    // Providers
    MockProvider,
    // Service
    DefaultPbxService,
};

#[cfg(feature = "asterisk")]
pub use pbx_core::AsteriskProvider;

#[cfg(feature = "twilio")]
pub use pbx_core::TwilioProvider;

/// Create a PBX service with mock provider for testing.
///
/// # Example
///
/// ```ignore
/// let service = swe_pbx::create_mock_service();
/// service.connect_all().await?;
/// ```
pub fn create_mock_service() -> DefaultPbxService {
    use std::sync::Arc;

    let provider = Arc::new(MockProvider::new());
    let ivr = Arc::new(IvrEngine::new(provider.clone()));
    let service = DefaultPbxService::new(ivr);

    // Note: caller needs to register provider and connect
    service
}

/// Prelude module for common imports.
pub mod prelude {
    pub use crate::{
        AudioPrompt, AudioSource, CallHandle, CallId, CallInfo, CallRequest, CallState,
        CallSummary, DefaultPbxService, DtmfTone, InputConfig, IvrAction, IvrEngine, IvrFlow,
        IvrFlowResult, IvrMenu, IvrMenuBuilder, IvrService, MenuRunner, MockProvider, PbxError,
        PbxEvent, PbxProvider, PbxResult, PbxService,
    };
}
