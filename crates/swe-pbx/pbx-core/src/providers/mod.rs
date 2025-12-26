//! PBX provider implementations.
//!
//! This module contains implementations for different telephony backends:
//! - Asterisk (AMI/ARI)
//! - Twilio
//! - Custom SIP

#[cfg(feature = "asterisk")]
pub mod asterisk;

#[cfg(feature = "twilio")]
pub mod twilio;

pub mod mock;

#[cfg(feature = "asterisk")]
pub use asterisk::AsteriskProvider;

#[cfg(feature = "twilio")]
pub use twilio::TwilioProvider;

pub use mock::MockProvider;
