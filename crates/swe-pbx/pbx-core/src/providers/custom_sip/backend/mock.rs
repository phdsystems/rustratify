//! Mock SIP backend for testing.
//!
//! This backend simulates SIP operations without actual network communication,
//! allowing unit tests to run without a real SIP server.

use super::{
    DialogHandle, DialogState, InviteRequest, SessionDescription, SipBackend, SipBackendConfig,
    SipBackendEvent, SipTransportType, TransportInfo,
};
use async_trait::async_trait;
use pbx_spi::{ProviderError, ProviderResult};
use std::any::Any;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use tokio::sync::{broadcast, RwLock};

/// Mock SIP backend for testing.
///
/// Simulates SIP operations and allows test code to inject events.
pub struct MockSipBackend {
    /// Backend name.
    name: String,
    /// Whether registered with SIP server.
    registered: AtomicBool,
    /// Whether initialized.
    initialized: AtomicBool,
    /// Configuration.
    config: RwLock<Option<SipBackendConfig>>,
    /// Active dialogs.
    dialogs: RwLock<HashMap<String, MockDialog>>,
    /// Event broadcaster.
    event_tx: broadcast::Sender<SipBackendEvent>,
    /// Call counter for generating IDs.
    call_counter: AtomicU64,
    /// Simulated failures for testing.
    failures: RwLock<MockFailures>,
}

/// State for a mocked dialog.
#[derive(Debug, Clone)]
#[allow(dead_code)]
struct MockDialog {
    pub handle: DialogHandle,
    pub state: DialogState,
    pub local_sdp: Option<SessionDescription>,
    pub remote_sdp: Option<SessionDescription>,
    pub from: String,
    pub to: String,
}

/// Configurable failures for testing error paths.
#[derive(Debug, Default)]
pub struct MockFailures {
    /// Fail next register attempt.
    pub fail_register: bool,
    /// Fail next invite attempt.
    pub fail_invite: bool,
    /// Fail next accept attempt.
    pub fail_accept: bool,
    /// Custom error message.
    pub error_message: Option<String>,
}

impl MockSipBackend {
    /// Create a new mock backend.
    pub fn new() -> Self {
        let (event_tx, _) = broadcast::channel(256);
        Self {
            name: "mock-sip".to_string(),
            registered: AtomicBool::new(false),
            initialized: AtomicBool::new(false),
            config: RwLock::new(None),
            dialogs: RwLock::new(HashMap::new()),
            event_tx,
            call_counter: AtomicU64::new(0),
            failures: RwLock::new(MockFailures::default()),
        }
    }

    /// Create with a custom name.
    pub fn with_name(name: impl Into<String>) -> Self {
        let mut backend = Self::new();
        backend.name = name.into();
        backend
    }

    /// Get a reference to configure failures for testing.
    pub async fn set_failures(&self, failures: MockFailures) {
        *self.failures.write().await = failures;
    }

    /// Simulate an incoming call.
    ///
    /// This creates a dialog and emits an IncomingInvite event.
    pub async fn simulate_incoming_call(
        &self,
        from: &str,
        to: &str,
        sdp: SessionDescription,
    ) -> DialogHandle {
        let dialog = self.create_dialog(from, to);

        let mock_dialog = MockDialog {
            handle: dialog.clone(),
            state: DialogState::Proceeding,
            local_sdp: None,
            remote_sdp: Some(sdp.clone()),
            from: from.to_string(),
            to: to.to_string(),
        };

        {
            let mut dialogs = self.dialogs.write().await;
            dialogs.insert(dialog.id().to_string(), mock_dialog);
        }

        let _ = self.event_tx.send(SipBackendEvent::IncomingInvite {
            dialog: dialog.clone(),
            from: from.to_string(),
            to: to.to_string(),
            sdp,
        });

        dialog
    }

    /// Simulate a registration state change.
    pub fn simulate_registration(&self, registered: bool, expires: Option<u32>) {
        self.registered.store(registered, Ordering::SeqCst);
        let _ = self.event_tx.send(SipBackendEvent::RegistrationChanged {
            registered,
            expires,
        });
    }

    /// Simulate receiving a BYE for a dialog.
    pub async fn simulate_bye(&self, dialog: &DialogHandle) {
        if let Some(mock_dialog) = self.dialogs.write().await.get_mut(dialog.id()) {
            mock_dialog.state = DialogState::Terminated;
        }
        let _ = self.event_tx.send(SipBackendEvent::ByeReceived {
            dialog: dialog.clone(),
        });
    }

    /// Simulate a transport error.
    pub fn simulate_transport_error(&self, error: &str) {
        let _ = self.event_tx.send(SipBackendEvent::TransportError {
            error: error.to_string(),
        });
    }

    /// Get all active dialogs for inspection.
    pub async fn get_dialogs(&self) -> Vec<DialogHandle> {
        let dialogs = self.dialogs.read().await;
        dialogs.values().map(|d| d.handle.clone()).collect()
    }

    /// Get dialog state.
    pub async fn get_dialog_state(&self, dialog: &DialogHandle) -> Option<DialogState> {
        let dialogs = self.dialogs.read().await;
        dialogs.get(dialog.id()).map(|d| d.state)
    }

    /// Check initialization status.
    pub fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::SeqCst)
    }

    fn create_dialog(&self, _from: &str, _to: &str) -> DialogHandle {
        let id = self.call_counter.fetch_add(1, Ordering::SeqCst);
        let call_id = format!("mock-call-{}", id);
        let local_tag = format!("mock-tag-{}", id);
        DialogHandle::new(call_id, local_tag)
    }

    #[allow(dead_code)]
    fn next_call_id(&self) -> String {
        let id = self.call_counter.fetch_add(1, Ordering::SeqCst);
        format!("mock-call-{}", id)
    }
}

impl Default for MockSipBackend {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SipBackend for MockSipBackend {
    fn name(&self) -> &str {
        &self.name
    }

    async fn initialize(&self, config: &SipBackendConfig) -> ProviderResult<()> {
        *self.config.write().await = Some(config.clone());
        self.initialized.store(true, Ordering::SeqCst);

        let _ = self.event_tx.send(SipBackendEvent::TransportConnected);
        Ok(())
    }

    async fn register(&self) -> ProviderResult<()> {
        if !self.initialized.load(Ordering::SeqCst) {
            return Err(ProviderError::NotConnected("Not initialized".to_string()));
        }

        let failures = self.failures.read().await;
        if failures.fail_register {
            let msg = failures
                .error_message
                .clone()
                .unwrap_or_else(|| "Mock register failure".to_string());
            return Err(ProviderError::AuthenticationFailed(msg));
        }
        drop(failures);

        self.registered.store(true, Ordering::SeqCst);

        let _ = self.event_tx.send(SipBackendEvent::RegistrationChanged {
            registered: true,
            expires: Some(3600),
        });

        Ok(())
    }

    async fn unregister(&self) -> ProviderResult<()> {
        self.registered.store(false, Ordering::SeqCst);

        let _ = self.event_tx.send(SipBackendEvent::RegistrationChanged {
            registered: false,
            expires: None,
        });

        Ok(())
    }

    fn is_registered(&self) -> bool {
        self.registered.load(Ordering::SeqCst)
    }

    async fn invite(&self, request: &InviteRequest) -> ProviderResult<DialogHandle> {
        if !self.is_registered() {
            return Err(ProviderError::NotConnected(
                "Not registered with SIP server".to_string(),
            ));
        }

        let failures = self.failures.read().await;
        if failures.fail_invite {
            let msg = failures
                .error_message
                .clone()
                .unwrap_or_else(|| "Mock invite failure".to_string());
            return Err(ProviderError::Network(msg));
        }
        drop(failures);

        let dialog = self.create_dialog(&request.from, &request.to);

        let mock_dialog = MockDialog {
            handle: dialog.clone(),
            state: DialogState::Calling,
            local_sdp: Some(request.sdp.clone()),
            remote_sdp: None,
            from: request.from.clone(),
            to: request.to.clone(),
        };

        {
            let mut dialogs = self.dialogs.write().await;
            dialogs.insert(dialog.id().to_string(), mock_dialog);
        }

        // Simulate immediate ringing
        let _ = self.event_tx.send(SipBackendEvent::ProvisionalResponse {
            dialog: dialog.clone(),
            code: 180,
            reason: "Ringing".to_string(),
        });

        let _ = self.event_tx.send(SipBackendEvent::DialogStateChanged {
            dialog: dialog.clone(),
            state: DialogState::Proceeding,
        });

        // Simulate answer after a short delay
        let dialog_clone = dialog.clone();
        let event_tx = self.event_tx.clone();
        tokio::spawn(async move {
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

            let answer_sdp = SessionDescription::from_raw("v=0\r\nm=audio 20000 RTP/AVP 0\r\n");

            let _ = event_tx.send(SipBackendEvent::FinalResponse {
                dialog: dialog_clone.clone(),
                code: 200,
                reason: "OK".to_string(),
                sdp: Some(answer_sdp),
            });

            let _ = event_tx.send(SipBackendEvent::DialogStateChanged {
                dialog: dialog_clone,
                state: DialogState::Confirmed,
            });
        });

        Ok(dialog)
    }

    async fn accept(&self, dialog: &DialogHandle, sdp: &SessionDescription) -> ProviderResult<()> {
        let failures = self.failures.read().await;
        if failures.fail_accept {
            let msg = failures
                .error_message
                .clone()
                .unwrap_or_else(|| "Mock accept failure".to_string());
            return Err(ProviderError::Internal(msg));
        }
        drop(failures);

        let mut dialogs = self.dialogs.write().await;
        let mock_dialog = dialogs
            .get_mut(dialog.id())
            .ok_or_else(|| ProviderError::CallNotFound(dialog.id().to_string()))?;

        mock_dialog.local_sdp = Some(sdp.clone());
        mock_dialog.state = DialogState::Confirmed;

        let _ = self.event_tx.send(SipBackendEvent::DialogStateChanged {
            dialog: dialog.clone(),
            state: DialogState::Confirmed,
        });

        Ok(())
    }

    async fn reject(&self, dialog: &DialogHandle, _code: u16) -> ProviderResult<()> {
        let mut dialogs = self.dialogs.write().await;
        if let Some(mock_dialog) = dialogs.get_mut(dialog.id()) {
            mock_dialog.state = DialogState::Terminated;
        }

        let _ = self.event_tx.send(SipBackendEvent::DialogStateChanged {
            dialog: dialog.clone(),
            state: DialogState::Terminated,
        });

        Ok(())
    }

    async fn bye(&self, dialog: &DialogHandle) -> ProviderResult<()> {
        let mut dialogs = self.dialogs.write().await;
        let mock_dialog = dialogs
            .get_mut(dialog.id())
            .ok_or_else(|| ProviderError::CallNotFound(dialog.id().to_string()))?;

        mock_dialog.state = DialogState::Terminated;

        let _ = self.event_tx.send(SipBackendEvent::DialogStateChanged {
            dialog: dialog.clone(),
            state: DialogState::Terminated,
        });

        Ok(())
    }

    async fn reinvite(
        &self,
        dialog: &DialogHandle,
        sdp: &SessionDescription,
    ) -> ProviderResult<()> {
        let mut dialogs = self.dialogs.write().await;
        let mock_dialog = dialogs
            .get_mut(dialog.id())
            .ok_or_else(|| ProviderError::CallNotFound(dialog.id().to_string()))?;

        mock_dialog.local_sdp = Some(sdp.clone());

        // Simulate 200 OK response
        let _ = self.event_tx.send(SipBackendEvent::FinalResponse {
            dialog: dialog.clone(),
            code: 200,
            reason: "OK".to_string(),
            sdp: Some(sdp.clone()),
        });

        Ok(())
    }

    async fn refer(&self, dialog: &DialogHandle, _target: &str) -> ProviderResult<()> {
        let dialogs = self.dialogs.read().await;
        if !dialogs.contains_key(dialog.id()) {
            return Err(ProviderError::CallNotFound(dialog.id().to_string()));
        }

        // Simulate successful REFER with 202 Accepted
        let _ = self.event_tx.send(SipBackendEvent::FinalResponse {
            dialog: dialog.clone(),
            code: 202,
            reason: "Accepted".to_string(),
            sdp: None,
        });

        Ok(())
    }

    async fn info(
        &self,
        dialog: &DialogHandle,
        _content_type: &str,
        _body: &[u8],
    ) -> ProviderResult<()> {
        let dialogs = self.dialogs.read().await;
        if !dialogs.contains_key(dialog.id()) {
            return Err(ProviderError::CallNotFound(dialog.id().to_string()));
        }

        // INFO requests are typically fire-and-forget
        Ok(())
    }

    fn subscribe_events(&self) -> broadcast::Receiver<SipBackendEvent> {
        self.event_tx.subscribe()
    }

    fn transport_info(&self) -> TransportInfo {
        TransportInfo {
            local_addr: "127.0.0.1:5060".to_string(),
            remote_addr: "127.0.0.1:5060".to_string(),
            transport: SipTransportType::Udp,
            tls_active: false,
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_mock_backend_initialize() {
        let backend = MockSipBackend::new();
        assert!(!backend.is_initialized());

        backend.initialize(&SipBackendConfig::default()).await.unwrap();
        assert!(backend.is_initialized());
    }

    #[tokio::test]
    async fn test_mock_backend_register() {
        let backend = MockSipBackend::new();
        backend.initialize(&SipBackendConfig::default()).await.unwrap();

        assert!(!backend.is_registered());
        backend.register().await.unwrap();
        assert!(backend.is_registered());

        backend.unregister().await.unwrap();
        assert!(!backend.is_registered());
    }

    #[tokio::test]
    async fn test_mock_backend_invite() {
        let backend = MockSipBackend::new();
        backend.initialize(&SipBackendConfig::default()).await.unwrap();
        backend.register().await.unwrap();

        let request = InviteRequest::new(
            "sip:user@example.com",
            "sip:caller@example.com",
            SessionDescription::default(),
        );

        let dialog = backend.invite(&request).await.unwrap();
        assert!(!dialog.is_confirmed());

        // Wait for simulated answer
        tokio::time::sleep(tokio::time::Duration::from_millis(150)).await;

        let dialogs = backend.get_dialogs().await;
        assert_eq!(dialogs.len(), 1);
    }

    #[tokio::test]
    async fn test_mock_backend_incoming_call() {
        let backend = MockSipBackend::new();
        backend.initialize(&SipBackendConfig::default()).await.unwrap();

        let mut events = backend.subscribe_events();

        let dialog = backend
            .simulate_incoming_call(
                "sip:caller@example.com",
                "sip:callee@example.com",
                SessionDescription::default(),
            )
            .await;

        // Should receive incoming invite event
        let event = events.recv().await.unwrap();
        assert!(matches!(event, SipBackendEvent::IncomingInvite { .. }));

        // Accept the call
        backend
            .accept(&dialog, &SessionDescription::default())
            .await
            .unwrap();

        let state = backend.get_dialog_state(&dialog).await;
        assert_eq!(state, Some(DialogState::Confirmed));
    }

    #[tokio::test]
    async fn test_mock_backend_failure_injection() {
        let backend = MockSipBackend::new();
        backend.initialize(&SipBackendConfig::default()).await.unwrap();

        backend
            .set_failures(MockFailures {
                fail_register: true,
                error_message: Some("Test failure".to_string()),
                ..Default::default()
            })
            .await;

        let result = backend.register().await;
        assert!(result.is_err());
    }
}
