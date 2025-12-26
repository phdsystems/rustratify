//! SIP backend abstraction layer.
//!
//! This module defines the `SipBackend` trait which abstracts over different
//! SIP library implementations (rsipstack, rvoip, rsip).

#[cfg(feature = "custom-sip-rsipstack")]
pub mod rsipstack;

#[cfg(feature = "custom-sip-rvoip")]
pub mod rvoip;

#[cfg(feature = "custom-sip-rsip")]
pub mod rsip_custom;

pub mod mock;

use async_trait::async_trait;
use pbx_spi::ProviderResult;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::sync::broadcast;

#[cfg(feature = "custom-sip-rsipstack")]
pub use rsipstack::RsipstackBackend;

#[cfg(feature = "custom-sip-rvoip")]
pub use rvoip::RvoipBackend;

#[cfg(feature = "custom-sip-rsip")]
pub use rsip_custom::RsipCustomBackend;

pub use mock::MockSipBackend;

// -----------------------------------------------------------------------------
// SipBackend Trait
// -----------------------------------------------------------------------------

/// Internal abstraction over SIP library implementations.
///
/// This trait is NOT exposed to consumers - only used within CustomSipProvider.
/// It allows swapping between rsipstack, rvoip-sip-core, and rsip+custom.
#[async_trait]
pub trait SipBackend: Send + Sync {
    /// Get the backend name for logging/debugging.
    fn name(&self) -> &str;

    /// Initialize the backend with configuration.
    async fn initialize(&self, config: &SipBackendConfig) -> ProviderResult<()>;

    /// Register with the SIP server.
    async fn register(&self) -> ProviderResult<()>;

    /// Unregister from the SIP server.
    async fn unregister(&self) -> ProviderResult<()>;

    /// Check if currently registered.
    fn is_registered(&self) -> bool;

    /// Create an outbound INVITE.
    async fn invite(&self, request: &InviteRequest) -> ProviderResult<DialogHandle>;

    /// Accept an incoming INVITE (send 200 OK).
    async fn accept(&self, dialog: &DialogHandle, sdp: &SessionDescription) -> ProviderResult<()>;

    /// Reject an incoming INVITE with a response code.
    async fn reject(&self, dialog: &DialogHandle, code: u16) -> ProviderResult<()>;

    /// Send BYE to terminate a dialog.
    async fn bye(&self, dialog: &DialogHandle) -> ProviderResult<()>;

    /// Send re-INVITE (for hold/resume/codec change).
    async fn reinvite(
        &self,
        dialog: &DialogHandle,
        sdp: &SessionDescription,
    ) -> ProviderResult<()>;

    /// Send REFER for call transfer.
    async fn refer(&self, dialog: &DialogHandle, target: &str) -> ProviderResult<()>;

    /// Send INFO request (for out-of-band DTMF, etc.).
    async fn info(
        &self,
        dialog: &DialogHandle,
        content_type: &str,
        body: &[u8],
    ) -> ProviderResult<()>;

    /// Subscribe to backend events.
    fn subscribe_events(&self) -> broadcast::Receiver<SipBackendEvent>;

    /// Get current transport information.
    fn transport_info(&self) -> TransportInfo;

    /// Downcast support for testing.
    fn as_any(&self) -> &dyn std::any::Any;
}

// -----------------------------------------------------------------------------
// Configuration Types
// -----------------------------------------------------------------------------

/// Backend-specific configuration derived from ExtendedSipConfig.
#[derive(Debug, Clone)]
pub struct SipBackendConfig {
    /// SIP server host.
    pub host: String,
    /// SIP server port.
    pub port: u16,
    /// Transport protocol.
    pub transport: SipTransportType,
    /// Authentication username.
    pub username: Option<String>,
    /// Authentication password.
    pub password: Option<String>,
    /// Authentication realm.
    pub realm: Option<String>,
    /// Local SIP port to bind.
    pub local_port: Option<u16>,
    /// User-Agent header value.
    pub user_agent: String,
    /// Registration expiry in seconds.
    pub register_expires: u32,
    /// Enable TLS certificate verification.
    pub verify_certificates: bool,
}

impl Default for SipBackendConfig {
    fn default() -> Self {
        Self {
            host: "localhost".to_string(),
            port: 5060,
            transport: SipTransportType::Udp,
            username: None,
            password: None,
            realm: None,
            local_port: None,
            user_agent: "swe-pbx/1.0".to_string(),
            register_expires: 3600,
            verify_certificates: true,
        }
    }
}

/// SIP transport protocol type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SipTransportType {
    #[default]
    Udp,
    Tcp,
    Tls,
    Ws,
    Wss,
}

impl SipTransportType {
    /// Check if this transport uses encryption.
    pub fn is_secure(&self) -> bool {
        matches!(self, Self::Tls | Self::Wss)
    }

    /// Get the default port for this transport.
    pub fn default_port(&self) -> u16 {
        match self {
            Self::Udp | Self::Tcp => 5060,
            Self::Tls => 5061,
            Self::Ws => 8080,
            Self::Wss => 8443,
        }
    }
}

// -----------------------------------------------------------------------------
// Dialog and Session Types
// -----------------------------------------------------------------------------

/// Handle to an active SIP dialog.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct DialogHandle {
    /// Unique dialog identifier.
    id: String,
    /// Call-ID header value.
    call_id: String,
    /// Local tag.
    local_tag: String,
    /// Remote tag (may be empty for early dialogs).
    remote_tag: Option<String>,
}

impl DialogHandle {
    /// Create a new dialog handle.
    pub fn new(call_id: impl Into<String>, local_tag: impl Into<String>) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::SeqCst);
        Self {
            id: format!("dialog-{}", id),
            call_id: call_id.into(),
            local_tag: local_tag.into(),
            remote_tag: None,
        }
    }

    /// Create with a remote tag (confirmed dialog).
    pub fn with_remote_tag(mut self, remote_tag: impl Into<String>) -> Self {
        self.remote_tag = Some(remote_tag.into());
        self
    }

    /// Get the unique dialog ID.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get the Call-ID.
    pub fn call_id(&self) -> &str {
        &self.call_id
    }

    /// Get the local tag.
    pub fn local_tag(&self) -> &str {
        &self.local_tag
    }

    /// Get the remote tag if present.
    pub fn remote_tag(&self) -> Option<&str> {
        self.remote_tag.as_deref()
    }

    /// Check if dialog is confirmed (has remote tag).
    pub fn is_confirmed(&self) -> bool {
        self.remote_tag.is_some()
    }
}

impl fmt::Debug for DialogHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DialogHandle")
            .field("id", &self.id)
            .field("call_id", &self.call_id)
            .field("confirmed", &self.is_confirmed())
            .finish()
    }
}

/// Request to create an outbound INVITE.
#[derive(Debug, Clone)]
pub struct InviteRequest {
    /// Destination URI (e.g., "sip:user@domain.com").
    pub to: String,
    /// From URI.
    pub from: String,
    /// SDP offer for media negotiation.
    pub sdp: SessionDescription,
    /// Additional SIP headers.
    pub headers: Vec<(String, String)>,
}

impl InviteRequest {
    /// Create a basic invite request.
    pub fn new(to: impl Into<String>, from: impl Into<String>, sdp: SessionDescription) -> Self {
        Self {
            to: to.into(),
            from: from.into(),
            sdp,
            headers: Vec::new(),
        }
    }

    /// Add a custom header.
    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }
}

/// Session Description Protocol (SDP) representation.
#[derive(Debug, Clone, Default)]
pub struct SessionDescription {
    /// Raw SDP content.
    pub raw: String,
    /// Origin line.
    pub origin: Option<SdpOrigin>,
    /// Connection information.
    pub connection: Option<SdpConnection>,
    /// Media descriptions.
    pub media: Vec<MediaDescription>,
}

impl SessionDescription {
    /// Create from raw SDP string.
    pub fn from_raw(raw: impl Into<String>) -> Self {
        Self {
            raw: raw.into(),
            ..Default::default()
        }
    }

    /// Check if this SDP represents a hold request.
    pub fn is_hold(&self) -> bool {
        self.raw.contains("a=sendonly") || self.raw.contains("c=IN IP4 0.0.0.0")
    }

    /// Get the raw SDP as bytes.
    pub fn as_bytes(&self) -> &[u8] {
        self.raw.as_bytes()
    }
}

/// SDP origin line (o=).
#[derive(Debug, Clone)]
pub struct SdpOrigin {
    pub username: String,
    pub session_id: u64,
    pub session_version: u64,
    pub net_type: String,
    pub addr_type: String,
    pub address: String,
}

/// SDP connection line (c=).
#[derive(Debug, Clone)]
pub struct SdpConnection {
    pub net_type: String,
    pub addr_type: String,
    pub address: String,
}

/// SDP media description (m=).
#[derive(Debug, Clone)]
pub struct MediaDescription {
    pub media_type: String,
    pub port: u16,
    pub protocol: String,
    pub formats: Vec<String>,
    pub attributes: Vec<String>,
}

// -----------------------------------------------------------------------------
// Event Types
// -----------------------------------------------------------------------------

/// Events emitted by the SIP backend.
#[derive(Debug, Clone)]
pub enum SipBackendEvent {
    /// Incoming INVITE request.
    IncomingInvite {
        dialog: DialogHandle,
        from: String,
        to: String,
        sdp: SessionDescription,
    },
    /// Dialog state changed.
    DialogStateChanged {
        dialog: DialogHandle,
        state: DialogState,
    },
    /// Received provisional response (1xx).
    ProvisionalResponse {
        dialog: DialogHandle,
        code: u16,
        reason: String,
    },
    /// Received final response (2xx-6xx).
    FinalResponse {
        dialog: DialogHandle,
        code: u16,
        reason: String,
        sdp: Option<SessionDescription>,
    },
    /// Received BYE request.
    ByeReceived {
        dialog: DialogHandle,
    },
    /// Received CANCEL request.
    CancelReceived {
        dialog: DialogHandle,
    },
    /// Received REFER request.
    ReferReceived {
        dialog: DialogHandle,
        refer_to: String,
    },
    /// Received INFO request (DTMF, etc.).
    InfoReceived {
        dialog: DialogHandle,
        content_type: String,
        body: Vec<u8>,
    },
    /// Registration state changed.
    RegistrationChanged {
        registered: bool,
        expires: Option<u32>,
    },
    /// Transport error occurred.
    TransportError {
        error: String,
    },
    /// Transport connected.
    TransportConnected,
    /// Transport disconnected.
    TransportDisconnected {
        reason: String,
    },
}

/// SIP dialog state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogState {
    /// INVITE sent, waiting for response.
    Calling,
    /// Received 1xx, ringing.
    Proceeding,
    /// Received 2xx, dialog established.
    Confirmed,
    /// BYE sent or received.
    Terminated,
    /// Error or timeout.
    Failed,
}

// -----------------------------------------------------------------------------
// Transport Info
// -----------------------------------------------------------------------------

/// Information about the current transport connection.
#[derive(Debug, Clone)]
pub struct TransportInfo {
    /// Local address and port.
    pub local_addr: String,
    /// Remote server address and port.
    pub remote_addr: String,
    /// Transport protocol in use.
    pub transport: SipTransportType,
    /// Whether TLS is active.
    pub tls_active: bool,
}

// -----------------------------------------------------------------------------
// Backend Factory
// -----------------------------------------------------------------------------

/// Which SIP backend to use.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SipBackendType {
    #[default]
    Rsipstack,
    RvoipSipCore,
    RsipCustom,
    Mock,
}

impl SipBackendType {
    /// Create the backend for this type.
    #[cfg(feature = "custom-sip")]
    pub fn create_backend(&self) -> ProviderResult<Box<dyn SipBackend>> {
        match self {
            #[cfg(feature = "custom-sip-rsipstack")]
            Self::Rsipstack => Ok(Box::new(RsipstackBackend::new())),

            #[cfg(feature = "custom-sip-rvoip")]
            Self::RvoipSipCore => Ok(Box::new(RvoipBackend::new())),

            #[cfg(feature = "custom-sip-rsip")]
            Self::RsipCustom => Ok(Box::new(RsipCustomBackend::new())),

            Self::Mock => Ok(Box::new(MockSipBackend::new())),

            #[allow(unreachable_patterns)]
            _ => Err(pbx_spi::ProviderError::Configuration(format!(
                "Backend {:?} not available - enable the corresponding feature",
                self
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dialog_handle_creation() {
        let handle = DialogHandle::new("call-123", "tag-abc");
        assert_eq!(handle.call_id(), "call-123");
        assert_eq!(handle.local_tag(), "tag-abc");
        assert!(!handle.is_confirmed());
    }

    #[test]
    fn test_dialog_handle_confirmed() {
        let handle = DialogHandle::new("call-123", "tag-abc").with_remote_tag("tag-xyz");
        assert!(handle.is_confirmed());
        assert_eq!(handle.remote_tag(), Some("tag-xyz"));
    }

    #[test]
    fn test_transport_type_secure() {
        assert!(!SipTransportType::Udp.is_secure());
        assert!(!SipTransportType::Tcp.is_secure());
        assert!(SipTransportType::Tls.is_secure());
        assert!(!SipTransportType::Ws.is_secure());
        assert!(SipTransportType::Wss.is_secure());
    }

    #[test]
    fn test_transport_type_default_port() {
        assert_eq!(SipTransportType::Udp.default_port(), 5060);
        assert_eq!(SipTransportType::Tls.default_port(), 5061);
        assert_eq!(SipTransportType::Wss.default_port(), 8443);
    }

    #[test]
    fn test_session_description_hold() {
        let hold_sdp = SessionDescription::from_raw("v=0\r\nc=IN IP4 0.0.0.0\r\n");
        assert!(hold_sdp.is_hold());

        let active_sdp = SessionDescription::from_raw("v=0\r\nc=IN IP4 192.168.1.1\r\n");
        assert!(!active_sdp.is_hold());
    }
}
