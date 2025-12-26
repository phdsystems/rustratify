//! # pbx-core
//!
//! Core implementation layer for the swe-pbx telephony framework.
//!
//! This crate provides the concrete implementations of service traits
//! and provider integrations. It serves as layer L3 in the Stratified
//! Encapsulation Architecture (SEA) pattern.
//!
//! ## Contents
//!
//! - **service**: `DefaultPbxService` implementation
//! - **providers**: Provider implementations (Asterisk, Twilio, Mock)
//! - **ivr**: IVR engine and menu runner
//!
//! ## Features
//!
//! - `asterisk` - Enable Asterisk AMI/ARI provider
//! - `twilio` - Enable Twilio REST/TwiML provider
//! - `all-providers` - Enable all provider implementations
//!
//! ## Usage
//!
//! This crate is not meant to be used directly by consumers.
//! Instead, use the `swe-pbx` facade crate which re-exports
//! the public API.

pub mod ivr;
pub mod providers;
pub mod service;

// Re-export main types
pub use ivr::{IvrEngine, MenuRunner};
pub use providers::MockProvider;
pub use service::DefaultPbxService;

#[cfg(feature = "asterisk")]
pub use providers::AsteriskProvider;

#[cfg(feature = "twilio")]
pub use providers::TwilioProvider;
