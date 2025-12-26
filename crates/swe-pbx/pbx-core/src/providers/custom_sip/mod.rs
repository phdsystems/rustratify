//! Custom SIP provider implementation.
//!
//! This module provides a production-ready SIP provider that supports:
//! - Multiple SIP library backends (rsipstack, rvoip, rsip)
//! - Full media stack (RTP/RTCP, codecs, DTMF)
//! - WebRTC bridging capabilities
//! - Retry/resilience integration
//!
//! # Example
//!
//! ```rust,ignore
//! use pbx_core::providers::custom_sip::{CustomSipProvider, ExtendedSipConfig};
//! use pbx_spi::{CustomSipConfig, PbxProvider};
//!
//! let config = ExtendedSipConfig::builder()
//!     .base(CustomSipConfig::builder()
//!         .sip_host("sip.example.com")
//!         .sip_port(5060)
//!         .username("user")
//!         .password("pass")
//!         .build())
//!     .build();
//!
//! let provider = CustomSipProvider::new(config)?;
//! provider.connect().await?;
//! ```

pub mod backend;
pub mod config;
pub mod media;
pub mod session;
pub mod webrtc;

use async_trait::async_trait;
use backend::{
    DialogHandle, InviteRequest, MockSipBackend, SipBackend, SipBackendEvent, SipBackendType,
};
use config::ExtendedSipConfig;
use media::{MediaManager, RtpSession};
use session::CallSession;
use webrtc::WebRtcGateway;

use pbx_spi::{
    AudioSource, CallId, CallInfo, CallState, ChannelId, DtmfInputConfig,
    HangupReason, PbxEvent, PbxProvider, ProviderConfig, ProviderError,
    ProviderHealth, ProviderResult, HealthStatus,
};

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};

pub use config::{
    AudioCodec, DtmfMode, ExtendedSipConfig as SipConfig, HealthConfig, MediaConfig, RetrySettings,
    SrtpKeyMethod, TurnServer, WebRtcConfig,
};

/// Production-ready custom SIP provider.
///
/// Implements the `PbxProvider` trait using a pluggable SIP backend architecture.
/// Supports multiple backends (rsipstack, rvoip, rsip) and includes full media
/// handling with optional WebRTC bridging.
pub struct CustomSipProvider {
    /// Extended configuration.
    config: ExtendedSipConfig,
    /// Base provider config (for trait impl).
    provider_config: ProviderConfig,
    /// SIP backend implementation.
    backend: Arc<dyn SipBackend>,
    /// Media manager.
    media_manager: Arc<MediaManager>,
    /// WebRTC gateway (optional).
    webrtc_gateway: Option<Arc<WebRtcGateway>>,
    /// Connection state.
    connected: AtomicBool,
    /// Call counter for ID generation.
    call_counter: AtomicU64,
    /// Channel counter for ID generation.
    channel_counter: AtomicU64,
    /// Active calls by call ID.
    calls: RwLock<HashMap<String, CallSession>>,
    /// Dialog to call ID mapping.
    dialog_to_call: RwLock<HashMap<String, CallId>>,
    /// Event broadcaster.
    event_tx: broadcast::Sender<PbxEvent>,
    /// Shutdown signal.
    shutdown_tx: broadcast::Sender<()>,
}

impl CustomSipProvider {
    /// Create a new provider with the default (mock) backend.
    pub fn new(config: ExtendedSipConfig) -> ProviderResult<Self> {
        Self::with_backend(config, SipBackendType::Mock)
    }

    /// Create a new provider with a specific backend type.
    pub fn with_backend(
        config: ExtendedSipConfig,
        backend_type: SipBackendType,
    ) -> ProviderResult<Self> {
        let backend: Arc<dyn SipBackend> = match backend_type {
            SipBackendType::Mock => Arc::new(MockSipBackend::new()),
            #[cfg(feature = "custom-sip-rsipstack")]
            SipBackendType::Rsipstack => {
                Arc::new(backend::rsipstack::RsipstackBackend::new()?)
            }
            #[cfg(feature = "custom-sip-rvoip")]
            SipBackendType::RvoipSipCore => {
                Arc::new(backend::rvoip::RvoipBackend::new()?)
            }
            #[cfg(feature = "custom-sip-rsip")]
            SipBackendType::RsipCustom => {
                Arc::new(backend::rsip_custom::RsipCustomBackend::new()?)
            }
            #[allow(unreachable_patterns)]
            _ => {
                return Err(ProviderError::Configuration(format!(
                    "Backend {:?} not available - enable the corresponding feature",
                    backend_type
                )));
            }
        };

        Self::with_custom_backend(config, backend)
    }

    /// Create with a custom backend implementation.
    pub fn with_custom_backend(
        config: ExtendedSipConfig,
        backend: Arc<dyn SipBackend>,
    ) -> ProviderResult<Self> {
        let media_manager = Arc::new(MediaManager::new(&config.media)?);

        let webrtc_gateway = config
            .webrtc
            .as_ref()
            .map(|wc| Arc::new(WebRtcGateway::new(wc.clone())));

        let (event_tx, _) = broadcast::channel(1024);
        let (shutdown_tx, _) = broadcast::channel(1);

        Ok(Self {
            provider_config: config.base.provider.clone(),
            config,
            backend,
            media_manager,
            webrtc_gateway,
            connected: AtomicBool::new(false),
            call_counter: AtomicU64::new(0),
            channel_counter: AtomicU64::new(0),
            calls: RwLock::new(HashMap::new()),
            dialog_to_call: RwLock::new(HashMap::new()),
            event_tx,
            shutdown_tx,
        })
    }

    /// Get the backend name.
    pub fn backend_name(&self) -> &str {
        self.backend.name()
    }

    /// Generate next call ID.
    fn next_call_id(&self) -> CallId {
        let id = self.call_counter.fetch_add(1, Ordering::SeqCst);
        CallId::new(format!("sip-call-{}", id))
    }

    /// Generate next channel ID.
    fn next_channel_id(&self) -> ChannelId {
        let id = self.channel_counter.fetch_add(1, Ordering::SeqCst);
        ChannelId::new(format!("sip-chan-{}", id))
    }

    /// Emit a PBX event.
    fn emit_event(&self, event: PbxEvent) {
        let _ = self.event_tx.send(event);
    }

    /// Get dialog for a call.
    async fn get_dialog(&self, call_id: &CallId) -> ProviderResult<DialogHandle> {
        let calls = self.calls.read().await;
        calls
            .get(call_id.as_str())
            .map(|s| s.dialog.clone())
            .ok_or_else(|| ProviderError::CallNotFound(call_id.to_string()))
    }

    /// Get RTP session for a call.
    async fn get_rtp_session(&self, call_id: &CallId) -> ProviderResult<Arc<RtpSession>> {
        let calls = self.calls.read().await;
        calls
            .get(call_id.as_str())
            .and_then(|s| s.rtp_session.clone())
            .ok_or_else(|| ProviderError::Media("No RTP session for call".to_string()))
    }

    /// Get channel ID for a call.
    async fn get_channel_id(&self, call_id: &CallId) -> Option<ChannelId> {
        let calls = self.calls.read().await;
        calls
            .get(call_id.as_str())
            .and_then(|s| s.info.channel_id.clone())
    }

    /// Update call state.
    async fn update_call_state(&self, call_id: &CallId, state: CallState) {
        let mut calls = self.calls.write().await;
        if let Some(session) = calls.get_mut(call_id.as_str()) {
            session.set_state(state);
        }
    }

    /// Start background event processor.
    fn start_event_processor(&self) {
        let mut backend_events = self.backend.subscribe_events();
        let event_tx = self.event_tx.clone();
        let mut shutdown = self.shutdown_tx.subscribe();

        tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = shutdown.recv() => {
                        tracing::debug!("Event processor shutting down");
                        break;
                    }
                    event = backend_events.recv() => {
                        if let Ok(event) = event {
                            Self::handle_backend_event_static(event, &event_tx);
                        }
                    }
                }
            }
        });
    }

    /// Handle a backend event (static version for spawned task).
    fn handle_backend_event_static(
        event: SipBackendEvent,
        _event_tx: &broadcast::Sender<PbxEvent>,
    ) {
        match event {
            SipBackendEvent::DialogStateChanged { dialog, state } => {
                tracing::debug!(
                    dialog_id = %dialog.id(),
                    ?state,
                    "Dialog state changed"
                );
            }
            SipBackendEvent::RegistrationChanged { registered, expires } => {
                tracing::info!(registered, ?expires, "Registration state changed");
            }
            SipBackendEvent::TransportError { error } => {
                tracing::error!(error = %error, "Transport error");
            }
            SipBackendEvent::ByeReceived { dialog } => {
                tracing::debug!(dialog_id = %dialog.id(), "BYE received");
            }
            _ => {}
        }
    }
}

#[async_trait]
impl PbxProvider for CustomSipProvider {
    fn name(&self) -> &str {
        &self.provider_config.name
    }

    fn is_connected(&self) -> bool {
        self.connected.load(Ordering::SeqCst) && self.backend.is_registered()
    }

    fn config(&self) -> &ProviderConfig {
        &self.provider_config
    }

    async fn connect(&self) -> ProviderResult<()> {
        tracing::info!(
            provider = %self.name(),
            backend = %self.backend.name(),
            host = %self.config.base.sip_host,
            "Connecting SIP provider"
        );

        // Initialize backend
        let backend_config = self.config.to_backend_config();
        self.backend.initialize(&backend_config).await?;

        // Register with SIP server
        self.backend.register().await?;

        // Start event processor
        self.start_event_processor();

        // Start media manager
        self.media_manager.start().await?;

        // Start WebRTC gateway if configured
        if let Some(ref gateway) = self.webrtc_gateway {
            gateway.start().await?;
        }

        self.connected.store(true, Ordering::SeqCst);

        self.emit_event(PbxEvent::Connected {
            provider: self.name().to_string(),
        });

        tracing::info!(provider = %self.name(), "SIP provider connected");
        Ok(())
    }

    async fn disconnect(&self) -> ProviderResult<()> {
        tracing::info!(provider = %self.name(), "Disconnecting SIP provider");

        // Signal shutdown
        let _ = self.shutdown_tx.send(());

        // Hangup all active calls
        let call_ids: Vec<CallId> = {
            let calls = self.calls.read().await;
            calls.keys().map(|k| CallId::new(k.clone())).collect()
        };

        for call_id in call_ids {
            if let Err(e) = self.hangup(&call_id).await {
                tracing::warn!(call_id = %call_id.as_str(), error = %e, "Failed to hangup call during disconnect");
            }
        }

        // Unregister
        self.backend.unregister().await?;

        // Stop media manager
        self.media_manager.stop().await;

        // Stop WebRTC gateway
        if let Some(ref gateway) = self.webrtc_gateway {
            gateway.stop().await;
        }

        self.connected.store(false, Ordering::SeqCst);

        self.emit_event(PbxEvent::Disconnected {
            provider: self.name().to_string(),
            reason: "shutdown".to_string(),
        });

        tracing::info!(provider = %self.name(), "SIP provider disconnected");
        Ok(())
    }

    async fn originate_call(&self, to: &str, from: &str) -> ProviderResult<CallId> {
        if !self.is_connected() {
            return Err(ProviderError::NotConnected(self.name().to_string()));
        }

        let call_id = self.next_call_id();
        let channel_id = self.next_channel_id();

        tracing::info!(
            call_id = %call_id.as_str(),
            to = %to,
            from = %from,
            "Originating call"
        );

        // Create RTP session
        let rtp_session = self.media_manager.create_session().await?;

        // Build SDP offer
        let sdp = self
            .media_manager
            .build_sdp_offer(&rtp_session, &self.config.media)?;

        // Create INVITE request
        let invite = InviteRequest::new(to, from, sdp);

        // Send INVITE
        let dialog = self.backend.invite(&invite).await?;

        // Create call session
        let mut session = CallSession::new_outbound(
            call_id.clone(),
            channel_id.clone(),
            from,
            to,
            dialog.clone(),
        );
        session.set_rtp_session(rtp_session);

        // Track the call
        {
            let mut calls = self.calls.write().await;
            calls.insert(call_id.as_str().to_string(), session);
        }
        {
            let mut d2c = self.dialog_to_call.write().await;
            d2c.insert(dialog.id().to_string(), call_id.clone());
        }

        self.emit_event(PbxEvent::OutgoingCall {
            call_id: call_id.clone(),
            channel_id,
            from: from.to_string(),
            to: to.to_string(),
        });

        Ok(call_id)
    }

    async fn answer(&self, call_id: &CallId) -> ProviderResult<()> {
        let (dialog, rtp_session) = {
            let calls = self.calls.read().await;
            let session = calls
                .get(call_id.as_str())
                .ok_or_else(|| ProviderError::CallNotFound(call_id.to_string()))?;
            (session.dialog.clone(), session.rtp_session.clone())
        };

        let rtp = rtp_session
            .ok_or_else(|| ProviderError::Media("No RTP session".to_string()))?;

        let sdp = self
            .media_manager
            .build_sdp_answer(&rtp, &self.config.media)?;

        self.backend.accept(&dialog, &sdp).await?;

        self.update_call_state(call_id, CallState::Answered).await;

        if let Some(channel_id) = self.get_channel_id(call_id).await {
            self.emit_event(PbxEvent::Answered {
                call_id: call_id.clone(),
                channel_id,
            });
        }

        tracing::info!(call_id = %call_id.as_str(), "Call answered");
        Ok(())
    }

    async fn hangup(&self, call_id: &CallId) -> ProviderResult<()> {
        let (dialog, session) = {
            let mut calls = self.calls.write().await;
            let session = calls
                .remove(call_id.as_str())
                .ok_or_else(|| ProviderError::CallNotFound(call_id.to_string()))?;
            (session.dialog.clone(), session)
        };

        // Remove dialog mapping
        {
            let mut d2c = self.dialog_to_call.write().await;
            d2c.remove(dialog.id());
        }

        // Get duration before consuming session parts
        let duration = session.duration_secs();
        let channel_id = session.info.channel_id.clone();

        // Clean up RTP session
        if let Some(rtp) = session.rtp_session {
            self.media_manager.destroy_session(rtp).await;
        }

        // Send BYE
        self.backend.bye(&dialog).await?;

        if let Some(channel_id) = channel_id {
            self.emit_event(PbxEvent::Hangup {
                call_id: call_id.clone(),
                channel_id,
                reason: HangupReason::Normal,
                duration_secs: duration,
            });
        }

        tracing::info!(call_id = %call_id.as_str(), "Call hung up");
        Ok(())
    }

    async fn hold(&self, call_id: &CallId) -> ProviderResult<()> {
        let dialog = self.get_dialog(call_id).await?;
        let hold_sdp = self.media_manager.build_hold_sdp()?;

        self.backend.reinvite(&dialog, &hold_sdp).await?;
        self.update_call_state(call_id, CallState::OnHold).await;

        if let Some(channel_id) = self.get_channel_id(call_id).await {
            self.emit_event(PbxEvent::Hold {
                call_id: call_id.clone(),
                channel_id,
            });
        }

        Ok(())
    }

    async fn unhold(&self, call_id: &CallId) -> ProviderResult<()> {
        let dialog = self.get_dialog(call_id).await?;
        let rtp = self.get_rtp_session(call_id).await?;
        let sdp = self
            .media_manager
            .build_sdp_offer(&rtp, &self.config.media)?;

        self.backend.reinvite(&dialog, &sdp).await?;
        self.update_call_state(call_id, CallState::Answered).await;

        if let Some(channel_id) = self.get_channel_id(call_id).await {
            self.emit_event(PbxEvent::Unhold {
                call_id: call_id.clone(),
                channel_id,
            });
        }

        Ok(())
    }

    async fn transfer(&self, call_id: &CallId, to: &str) -> ProviderResult<()> {
        let dialog = self.get_dialog(call_id).await?;

        self.backend.refer(&dialog, to).await?;

        self.update_call_state(call_id, CallState::Transferring).await;

        if let Some(channel_id) = self.get_channel_id(call_id).await {
            self.emit_event(PbxEvent::TransferStarted {
                call_id: call_id.clone(),
                channel_id,
                target: to.to_string(),
            });
        }

        Ok(())
    }

    async fn play_audio(&self, call_id: &CallId, audio: &AudioSource) -> ProviderResult<String> {
        let rtp = self.get_rtp_session(call_id).await?;
        let audio_stream = self.media_manager.prepare_audio(audio).await?;
        let playback_id = self.media_manager.play(&rtp, audio_stream).await?;

        if let Some(channel_id) = self.get_channel_id(call_id).await {
            self.emit_event(PbxEvent::PlaybackStarted {
                call_id: call_id.clone(),
                channel_id,
                playback_id: playback_id.clone(),
            });
        }

        Ok(playback_id)
    }

    async fn stop_playback(&self, call_id: &CallId, playback_id: &str) -> ProviderResult<()> {
        let rtp = self.get_rtp_session(call_id).await?;
        self.media_manager.stop_playback(&rtp, playback_id).await?;

        if let Some(channel_id) = self.get_channel_id(call_id).await {
            self.emit_event(PbxEvent::PlaybackFinished {
                call_id: call_id.clone(),
                channel_id,
                playback_id: playback_id.to_string(),
            });
        }

        Ok(())
    }

    async fn collect_dtmf(
        &self,
        call_id: &CallId,
        config: &DtmfInputConfig,
    ) -> ProviderResult<String> {
        let rtp = self.get_rtp_session(call_id).await?;

        match self.config.media.dtmf_mode {
            config::DtmfMode::Rfc2833 => {
                self.media_manager.collect_dtmf_rfc2833(&rtp, config).await
            }
            config::DtmfMode::Inband => {
                self.media_manager.collect_dtmf_inband(&rtp, config).await
            }
            config::DtmfMode::SipInfo => {
                // Collect from INFO requests - simplified implementation
                self.media_manager.collect_dtmf_rfc2833(&rtp, config).await
            }
        }
    }

    async fn send_dtmf(&self, call_id: &CallId, digits: &str) -> ProviderResult<()> {
        match self.config.media.dtmf_mode {
            config::DtmfMode::Rfc2833 => {
                let rtp = self.get_rtp_session(call_id).await?;
                self.media_manager.send_dtmf_rfc2833(&rtp, digits).await
            }
            config::DtmfMode::Inband => {
                let rtp = self.get_rtp_session(call_id).await?;
                self.media_manager.send_dtmf_inband(&rtp, digits).await
            }
            config::DtmfMode::SipInfo => {
                let dialog = self.get_dialog(call_id).await?;
                // Send DTMF via SIP INFO
                let body = format!("Signal={}\r\nDuration=200\r\n", digits);
                self.backend
                    .info(&dialog, "application/dtmf-relay", body.as_bytes())
                    .await
            }
        }
    }

    async fn start_recording(&self, call_id: &CallId) -> ProviderResult<String> {
        let rtp = self.get_rtp_session(call_id).await?;
        let recording_id = self.media_manager.start_recording(&rtp).await?;

        // Store recording ID in session
        {
            let mut calls = self.calls.write().await;
            if let Some(session) = calls.get_mut(call_id.as_str()) {
                session.recording_id = Some(recording_id.clone());
            }
        }

        if let Some(channel_id) = self.get_channel_id(call_id).await {
            self.emit_event(PbxEvent::RecordingStarted {
                call_id: call_id.clone(),
                channel_id,
                recording_id: recording_id.clone(),
            });
        }

        Ok(recording_id)
    }

    async fn stop_recording(&self, call_id: &CallId, recording_id: &str) -> ProviderResult<()> {
        let rtp = self.get_rtp_session(call_id).await?;
        self.media_manager.stop_recording(&rtp, recording_id).await?;

        // Clear recording ID
        {
            let mut calls = self.calls.write().await;
            if let Some(session) = calls.get_mut(call_id.as_str()) {
                session.recording_id = None;
            }
        }

        if let Some(channel_id) = self.get_channel_id(call_id).await {
            self.emit_event(PbxEvent::RecordingStopped {
                call_id: call_id.clone(),
                channel_id,
                recording_id: recording_id.to_string(),
                duration_secs: 0, // TODO: track actual duration
            });
        }

        Ok(())
    }

    async fn get_call_info(&self, call_id: &CallId) -> ProviderResult<CallInfo> {
        let calls = self.calls.read().await;
        calls
            .get(call_id.as_str())
            .map(|s| s.info.clone())
            .ok_or_else(|| ProviderError::CallNotFound(call_id.to_string()))
    }

    async fn get_active_calls(&self) -> ProviderResult<Vec<CallInfo>> {
        let calls = self.calls.read().await;
        Ok(calls.values().map(|s| s.info.clone()).collect())
    }

    fn subscribe_events(&self) -> broadcast::Receiver<PbxEvent> {
        self.event_tx.subscribe()
    }
}

#[async_trait]
impl ProviderHealth for CustomSipProvider {
    async fn health_check(&self) -> ProviderResult<HealthStatus> {
        if !self.connected.load(Ordering::SeqCst) {
            return Ok(HealthStatus::unhealthy("Not connected"));
        }

        if !self.backend.is_registered() {
            return Ok(HealthStatus::unhealthy("Not registered with SIP server"));
        }

        let active_calls = {
            let calls = self.calls.read().await;
            calls.len()
        };

        let media_healthy = self.media_manager.health_check().await;
        if !media_healthy {
            return Ok(HealthStatus {
                healthy: false,
                message: "Media subsystem unhealthy (degraded)".to_string(),
                active_calls,
                latency_ms: None,
            });
        }

        if let Some(ref gateway) = self.webrtc_gateway {
            if !gateway.health_check().await {
                return Ok(HealthStatus {
                    healthy: false,
                    message: "WebRTC gateway degraded".to_string(),
                    active_calls,
                    latency_ms: None,
                });
            }
        }

        Ok(HealthStatus::healthy(
            format!("Backend: {}", self.backend.name()),
            active_calls,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pbx_spi::{CallDirection, CustomSipConfig};

    fn create_test_config() -> ExtendedSipConfig {
        ExtendedSipConfig::builder()
            .base(CustomSipConfig::default())
            .build()
    }

    #[tokio::test]
    async fn test_provider_creation() {
        let config = create_test_config();
        let provider = CustomSipProvider::new(config).unwrap();

        assert_eq!(provider.backend_name(), "mock-sip");
        assert!(!provider.is_connected());
    }

    #[tokio::test]
    async fn test_provider_connect_disconnect() {
        let config = create_test_config();
        let provider = CustomSipProvider::new(config).unwrap();

        provider.connect().await.unwrap();
        assert!(provider.is_connected());

        provider.disconnect().await.unwrap();
        assert!(!provider.is_connected());
    }

    #[tokio::test]
    async fn test_originate_call() {
        let config = create_test_config();
        let provider = CustomSipProvider::new(config).unwrap();

        provider.connect().await.unwrap();

        let call_id = provider
            .originate_call("+15551234567", "+15559876543")
            .await
            .unwrap();

        let info = provider.get_call_info(&call_id).await.unwrap();
        assert_eq!(info.destination, "+15551234567");
        assert_eq!(info.direction, CallDirection::Outbound);

        let active = provider.get_active_calls().await.unwrap();
        assert_eq!(active.len(), 1);

        provider.hangup(&call_id).await.unwrap();

        let active = provider.get_active_calls().await.unwrap();
        assert_eq!(active.len(), 0);
    }

    #[tokio::test]
    async fn test_health_check() {
        let config = create_test_config();
        let provider = CustomSipProvider::new(config).unwrap();

        // Not connected
        let status = provider.health_check().await.unwrap();
        assert!(!status.healthy);

        // Connected
        provider.connect().await.unwrap();
        let status = provider.health_check().await.unwrap();
        assert!(status.healthy);
    }

    #[tokio::test]
    async fn test_event_subscription() {
        let config = create_test_config();
        let provider = CustomSipProvider::new(config).unwrap();

        let mut events = provider.subscribe_events();

        provider.connect().await.unwrap();

        // Should receive Connected event
        let event = tokio::time::timeout(
            std::time::Duration::from_millis(100),
            events.recv(),
        )
        .await
        .unwrap()
        .unwrap();

        assert!(matches!(event, PbxEvent::Connected { .. }));
    }
}
