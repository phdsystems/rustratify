//! Provider traits for PBX implementations.
//!
//! Defines the `PbxProvider` trait that all telephony backends must implement.

use async_trait::async_trait;
use tokio::sync::broadcast;

use crate::config::ProviderConfig;
use crate::errors::ProviderResult;
use crate::events::PbxEvent;
use crate::models::{AudioSource, CallId, CallInfo, ChannelId, DtmfInputConfig};

/// Core provider trait for PBX implementations.
///
/// Providers implement this trait to integrate with different telephony
/// backends (Asterisk, Twilio, custom SIP, etc.).
#[async_trait]
pub trait PbxProvider: Send + Sync {
    /// Get the provider name.
    fn name(&self) -> &str;

    /// Check if the provider is connected.
    fn is_connected(&self) -> bool;

    /// Get provider configuration.
    fn config(&self) -> &ProviderConfig;

    /// Connect to the provider backend.
    async fn connect(&self) -> ProviderResult<()>;

    /// Disconnect from the provider backend.
    async fn disconnect(&self) -> ProviderResult<()>;

    /// Originate a new outbound call.
    ///
    /// # Arguments
    /// * `to` - Destination address (phone number, SIP URI, extension)
    /// * `from` - Caller ID to present
    ///
    /// # Returns
    /// * `CallId` for the new call
    async fn originate_call(&self, to: &str, from: &str) -> ProviderResult<CallId>;

    /// Answer an incoming call.
    async fn answer(&self, call_id: &CallId) -> ProviderResult<()>;

    /// Hang up a call.
    async fn hangup(&self, call_id: &CallId) -> ProviderResult<()>;

    /// Place a call on hold.
    async fn hold(&self, call_id: &CallId) -> ProviderResult<()>;

    /// Resume a call from hold.
    async fn unhold(&self, call_id: &CallId) -> ProviderResult<()>;

    /// Transfer a call to another destination.
    ///
    /// # Arguments
    /// * `call_id` - The call to transfer
    /// * `to` - Transfer destination
    async fn transfer(&self, call_id: &CallId, to: &str) -> ProviderResult<()>;

    /// Play audio to a call.
    ///
    /// # Arguments
    /// * `call_id` - The call to play audio on
    /// * `audio` - Audio source (URL, file, TTS, etc.)
    ///
    /// # Returns
    /// * Playback ID that can be used to stop playback
    async fn play_audio(&self, call_id: &CallId, audio: &AudioSource) -> ProviderResult<String>;

    /// Stop audio playback.
    async fn stop_playback(&self, call_id: &CallId, playback_id: &str) -> ProviderResult<()>;

    /// Collect DTMF input from a call.
    ///
    /// # Arguments
    /// * `call_id` - The call to collect input from
    /// * `config` - DTMF collection configuration
    ///
    /// # Returns
    /// * Collected digits as a string
    async fn collect_dtmf(
        &self,
        call_id: &CallId,
        config: &DtmfInputConfig,
    ) -> ProviderResult<String>;

    /// Send DTMF tones on a call.
    ///
    /// # Arguments
    /// * `call_id` - The call to send DTMF on
    /// * `digits` - DTMF digits to send
    async fn send_dtmf(&self, call_id: &CallId, digits: &str) -> ProviderResult<()>;

    /// Start recording a call.
    ///
    /// # Returns
    /// * Recording ID
    async fn start_recording(&self, call_id: &CallId) -> ProviderResult<String>;

    /// Stop recording a call.
    async fn stop_recording(&self, call_id: &CallId, recording_id: &str) -> ProviderResult<()>;

    /// Get information about an active call.
    async fn get_call_info(&self, call_id: &CallId) -> ProviderResult<CallInfo>;

    /// Get all active calls.
    async fn get_active_calls(&self) -> ProviderResult<Vec<CallInfo>>;

    /// Subscribe to provider events.
    ///
    /// Returns a broadcast receiver for real-time PBX events.
    fn subscribe_events(&self) -> broadcast::Receiver<PbxEvent>;
}

/// Extended provider capabilities (optional).
///
/// Providers can implement additional features beyond the core trait.
#[async_trait]
pub trait PbxProviderExt: PbxProvider {
    /// Bridge two calls together.
    async fn bridge(&self, call_id_a: &CallId, call_id_b: &CallId) -> ProviderResult<()>;

    /// Create a conference.
    ///
    /// # Returns
    /// * Conference ID
    async fn create_conference(&self) -> ProviderResult<String>;

    /// Add a call to a conference.
    async fn add_to_conference(
        &self,
        call_id: &CallId,
        conference_id: &str,
    ) -> ProviderResult<()>;

    /// Remove a call from a conference.
    async fn remove_from_conference(
        &self,
        call_id: &CallId,
        conference_id: &str,
    ) -> ProviderResult<()>;

    /// Mute a call.
    async fn mute(&self, call_id: &CallId) -> ProviderResult<()>;

    /// Unmute a call.
    async fn unmute(&self, call_id: &CallId) -> ProviderResult<()>;

    /// Get channel by ID.
    async fn get_channel(&self, channel_id: &ChannelId) -> ProviderResult<CallInfo>;
}

/// Provider health check trait.
#[async_trait]
pub trait ProviderHealth: Send + Sync {
    /// Check if the provider is healthy and operational.
    async fn health_check(&self) -> ProviderResult<HealthStatus>;
}

/// Health status of a provider.
#[derive(Debug, Clone)]
pub struct HealthStatus {
    /// Whether the provider is healthy
    pub healthy: bool,
    /// Status message
    pub message: String,
    /// Number of active calls
    pub active_calls: usize,
    /// Latency to backend in milliseconds
    pub latency_ms: Option<u64>,
}

impl HealthStatus {
    pub fn healthy(message: impl Into<String>, active_calls: usize) -> Self {
        Self {
            healthy: true,
            message: message.into(),
            active_calls,
            latency_ms: None,
        }
    }

    pub fn unhealthy(message: impl Into<String>) -> Self {
        Self {
            healthy: false,
            message: message.into(),
            active_calls: 0,
            latency_ms: None,
        }
    }

    pub fn with_latency(mut self, latency_ms: u64) -> Self {
        self.latency_ms = Some(latency_ms);
        self
    }
}
