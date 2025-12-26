//! PBX provider implementations.
//!
//! This module contains implementations for different telephony backends:
//! - Asterisk (AMI/ARI)
//! - Twilio
//! - Custom SIP (rsipstack, rvoip, rsip)

#[cfg(feature = "asterisk")]
pub mod asterisk;

#[cfg(feature = "twilio")]
pub mod twilio;

#[cfg(feature = "custom-sip")]
pub mod custom_sip;

pub mod mock;

#[cfg(feature = "asterisk")]
pub use asterisk::AsteriskProvider;

#[cfg(feature = "twilio")]
pub use twilio::TwilioProvider;

#[cfg(feature = "custom-sip")]
pub use custom_sip::CustomSipProvider;

pub use mock::MockProvider;
