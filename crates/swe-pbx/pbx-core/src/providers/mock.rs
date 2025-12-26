//! Mock provider for testing.
//!
//! Simulates PBX operations without requiring a real telephony backend.

use async_trait::async_trait;
use pbx_spi::{
    AudioSource, CallDirection, CallId, CallInfo, CallState, ChannelId, DtmfInputConfig,
    HangupReason, PbxEvent, PbxProvider, ProviderConfig, ProviderError, ProviderResult,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use tokio::sync::{broadcast, RwLock};
use tracing::{debug, info};

/// Mock PBX provider for testing.
pub struct MockProvider {
    config: ProviderConfig,
    connected: AtomicBool,
    call_counter: AtomicU64,
    calls: RwLock<HashMap<String, CallInfo>>,
    event_tx: broadcast::Sender<PbxEvent>,
    /// Simulated DTMF responses
    dtmf_responses: RwLock<HashMap<String, String>>,
}

impl MockProvider {
    /// Create a new mock provider.
    pub fn new() -> Self {
        let (event_tx, _) = broadcast::channel(256);
        Self {
            config: ProviderConfig {
                name: "mock".to_string(),
                ..Default::default()
            },
            connected: AtomicBool::new(false),
            call_counter: AtomicU64::new(0),
            calls: RwLock::new(HashMap::new()),
            event_tx,
            dtmf_responses: RwLock::new(HashMap::new()),
        }
    }

    /// Set a simulated DTMF response for a call.
    pub async fn set_dtmf_response(&self, call_id: &str, response: &str) {
        let mut responses = self.dtmf_responses.write().await;
        responses.insert(call_id.to_string(), response.to_string());
    }

    /// Generate a new call ID.
    fn next_call_id(&self) -> CallId {
        let id = self.call_counter.fetch_add(1, Ordering::SeqCst);
        CallId::new(format!("mock-call-{}", id))
    }

    /// Generate a new channel ID.
    fn next_channel_id(&self) -> ChannelId {
        let id = self.call_counter.fetch_add(1, Ordering::SeqCst);
        ChannelId::new(format!("mock-chan-{}", id))
    }

    /// Emit an event.
    fn emit_event(&self, event: PbxEvent) {
        let _ = self.event_tx.send(event);
    }
}

impl Default for MockProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl PbxProvider for MockProvider {
    fn name(&self) -> &str {
        &self.config.name
    }

    fn is_connected(&self) -> bool {
        self.connected.load(Ordering::SeqCst)
    }

    fn config(&self) -> &ProviderConfig {
        &self.config
    }

    async fn connect(&self) -> ProviderResult<()> {
        info!("Mock provider connecting");
        self.connected.store(true, Ordering::SeqCst);
        self.emit_event(PbxEvent::Connected {
            provider: self.name().to_string(),
        });
        Ok(())
    }

    async fn disconnect(&self) -> ProviderResult<()> {
        info!("Mock provider disconnecting");
        self.connected.store(false, Ordering::SeqCst);
        self.emit_event(PbxEvent::Disconnected {
            provider: self.name().to_string(),
            reason: "shutdown".to_string(),
        });
        Ok(())
    }

    async fn originate_call(&self, to: &str, from: &str) -> ProviderResult<CallId> {
        if !self.is_connected() {
            return Err(ProviderError::NotConnected("Mock provider".to_string()));
        }

        let call_id = self.next_call_id();
        let channel_id = self.next_channel_id();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let info = CallInfo {
            call_id: call_id.clone(),
            channel_id: Some(channel_id.clone()),
            caller_id: from.to_string(),
            destination: to.to_string(),
            direction: CallDirection::Outbound,
            state: CallState::Initiating,
            start_time: Some(now),
            answer_time: None,
            end_time: None,
        };

        let mut calls = self.calls.write().await;
        calls.insert(call_id.as_str().to_string(), info);

        debug!(call_id = %call_id, to = %to, from = %from, "Mock originate call");

        self.emit_event(PbxEvent::OutgoingCall {
            call_id: call_id.clone(),
            channel_id,
            from: from.to_string(),
            to: to.to_string(),
        });

        Ok(call_id)
    }

    async fn answer(&self, call_id: &CallId) -> ProviderResult<()> {
        let mut calls = self.calls.write().await;
        let info = calls
            .get_mut(call_id.as_str())
            .ok_or_else(|| ProviderError::CallNotFound(call_id.to_string()))?;

        info.state = CallState::Answered;
        info.answer_time = Some(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        );

        if let Some(channel_id) = &info.channel_id {
            self.emit_event(PbxEvent::Answered {
                call_id: call_id.clone(),
                channel_id: channel_id.clone(),
            });
        }

        Ok(())
    }

    async fn hangup(&self, call_id: &CallId) -> ProviderResult<()> {
        let mut calls = self.calls.write().await;
        let info = calls
            .remove(call_id.as_str())
            .ok_or_else(|| ProviderError::CallNotFound(call_id.to_string()))?;

        if let Some(channel_id) = info.channel_id {
            self.emit_event(PbxEvent::Hangup {
                call_id: call_id.clone(),
                channel_id,
                reason: HangupReason::Normal,
                duration_secs: info.answer_time.map(|t| {
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs()
                        - t
                }),
            });
        }

        Ok(())
    }

    async fn hold(&self, call_id: &CallId) -> ProviderResult<()> {
        let mut calls = self.calls.write().await;
        let info = calls
            .get_mut(call_id.as_str())
            .ok_or_else(|| ProviderError::CallNotFound(call_id.to_string()))?;
        info.state = CallState::OnHold;
        Ok(())
    }

    async fn unhold(&self, call_id: &CallId) -> ProviderResult<()> {
        let mut calls = self.calls.write().await;
        let info = calls
            .get_mut(call_id.as_str())
            .ok_or_else(|| ProviderError::CallNotFound(call_id.to_string()))?;
        info.state = CallState::Answered;
        Ok(())
    }

    async fn transfer(&self, call_id: &CallId, to: &str) -> ProviderResult<()> {
        let calls = self.calls.read().await;
        let info = calls
            .get(call_id.as_str())
            .ok_or_else(|| ProviderError::CallNotFound(call_id.to_string()))?;

        if let Some(channel_id) = &info.channel_id {
            self.emit_event(PbxEvent::TransferStarted {
                call_id: call_id.clone(),
                channel_id: channel_id.clone(),
                target: to.to_string(),
            });
        }

        debug!(call_id = %call_id, to = %to, "Mock transfer");
        Ok(())
    }

    async fn play_audio(&self, call_id: &CallId, _audio: &AudioSource) -> ProviderResult<String> {
        let calls = self.calls.read().await;
        if !calls.contains_key(call_id.as_str()) {
            return Err(ProviderError::CallNotFound(call_id.to_string()));
        }

        let playback_id = format!("playback-{}", uuid_simple());
        debug!(call_id = %call_id, playback_id = %playback_id, "Mock play audio");
        Ok(playback_id)
    }

    async fn stop_playback(&self, call_id: &CallId, playback_id: &str) -> ProviderResult<()> {
        debug!(call_id = %call_id, playback_id = %playback_id, "Mock stop playback");
        Ok(())
    }

    async fn collect_dtmf(
        &self,
        call_id: &CallId,
        _config: &DtmfInputConfig,
    ) -> ProviderResult<String> {
        let responses = self.dtmf_responses.read().await;
        let response = responses
            .get(call_id.as_str())
            .cloned()
            .unwrap_or_else(|| "1".to_string());
        debug!(call_id = %call_id, response = %response, "Mock collect DTMF");
        Ok(response)
    }

    async fn send_dtmf(&self, call_id: &CallId, digits: &str) -> ProviderResult<()> {
        debug!(call_id = %call_id, digits = %digits, "Mock send DTMF");
        Ok(())
    }

    async fn start_recording(&self, call_id: &CallId) -> ProviderResult<String> {
        let recording_id = format!("recording-{}", uuid_simple());
        debug!(call_id = %call_id, recording_id = %recording_id, "Mock start recording");
        Ok(recording_id)
    }

    async fn stop_recording(&self, call_id: &CallId, recording_id: &str) -> ProviderResult<()> {
        debug!(call_id = %call_id, recording_id = %recording_id, "Mock stop recording");
        Ok(())
    }

    async fn get_call_info(&self, call_id: &CallId) -> ProviderResult<CallInfo> {
        let calls = self.calls.read().await;
        calls
            .get(call_id.as_str())
            .cloned()
            .ok_or_else(|| ProviderError::CallNotFound(call_id.to_string()))
    }

    async fn get_active_calls(&self) -> ProviderResult<Vec<CallInfo>> {
        let calls = self.calls.read().await;
        Ok(calls.values().cloned().collect())
    }

    fn subscribe_events(&self) -> broadcast::Receiver<PbxEvent> {
        self.event_tx.subscribe()
    }
}

/// Generate a simple UUID-like string.
fn uuid_simple() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{:x}", now)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_mock_provider_connect() {
        let provider = MockProvider::new();
        assert!(!provider.is_connected());

        provider.connect().await.unwrap();
        assert!(provider.is_connected());

        provider.disconnect().await.unwrap();
        assert!(!provider.is_connected());
    }

    #[tokio::test]
    async fn test_mock_provider_call() {
        let provider = MockProvider::new();
        provider.connect().await.unwrap();

        let call_id = provider
            .originate_call("+15551234567", "+15559876543")
            .await
            .unwrap();

        let info = provider.get_call_info(&call_id).await.unwrap();
        assert_eq!(info.destination, "+15551234567");
        assert_eq!(info.state, CallState::Initiating);

        provider.answer(&call_id).await.unwrap();
        let info = provider.get_call_info(&call_id).await.unwrap();
        assert_eq!(info.state, CallState::Answered);

        provider.hangup(&call_id).await.unwrap();
        assert!(provider.get_call_info(&call_id).await.is_err());
    }
}
