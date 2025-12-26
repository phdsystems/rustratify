//! WebRTC bridge module.
//!
//! Provides SIP-to-WebRTC gateway functionality for browser-based endpoints.

pub mod ice;
pub mod sdp;

use super::backend::SessionDescription;
use super::config::WebRtcConfig;
use pbx_spi::ProviderResult;
use std::sync::atomic::AtomicBool;

/// WebRTC gateway for bridging SIP calls to browser endpoints.
pub struct WebRtcGateway {
    config: WebRtcConfig,
    running: AtomicBool,
}

impl WebRtcGateway {
    /// Create a new WebRTC gateway.
    pub fn new(config: WebRtcConfig) -> Self {
        Self {
            config,
            running: AtomicBool::new(false),
        }
    }

    /// Start the gateway.
    pub async fn start(&self) -> ProviderResult<()> {
        self.running.store(true, std::sync::atomic::Ordering::SeqCst);
        tracing::info!(
            stun_servers = ?self.config.stun_servers,
            "WebRTC gateway started"
        );
        Ok(())
    }

    /// Stop the gateway.
    pub async fn stop(&self) {
        self.running.store(false, std::sync::atomic::Ordering::SeqCst);
        tracing::info!("WebRTC gateway stopped");
    }

    /// Health check.
    pub async fn health_check(&self) -> bool {
        self.running.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Transform SIP SDP to WebRTC SDP.
    pub fn sip_to_webrtc_sdp(&self, sip_sdp: &SessionDescription) -> ProviderResult<String> {
        sdp::transform_sip_to_webrtc(&sip_sdp.raw, &self.config)
    }

    /// Transform WebRTC SDP to SIP SDP.
    pub fn webrtc_to_sip_sdp(&self, webrtc_sdp: &str) -> ProviderResult<SessionDescription> {
        let sip_sdp = sdp::transform_webrtc_to_sip(webrtc_sdp)?;
        Ok(SessionDescription::from_raw(sip_sdp))
    }

    /// Get ICE candidates for a session.
    pub async fn gather_ice_candidates(&self) -> ProviderResult<Vec<IceCandidate>> {
        ice::gather_candidates(&self.config).await
    }
}

/// ICE candidate.
#[derive(Debug, Clone)]
pub struct IceCandidate {
    pub foundation: String,
    pub component: u32,
    pub protocol: String,
    pub priority: u32,
    pub address: String,
    pub port: u16,
    pub candidate_type: String,
    pub related_address: Option<String>,
    pub related_port: Option<u16>,
}

impl IceCandidate {
    /// Convert to SDP attribute format.
    pub fn to_sdp_attribute(&self) -> String {
        let mut attr = format!(
            "candidate:{} {} {} {} {} {} typ {}",
            self.foundation,
            self.component,
            self.protocol,
            self.priority,
            self.address,
            self.port,
            self.candidate_type
        );

        if let (Some(addr), Some(port)) = (&self.related_address, self.related_port) {
            attr.push_str(&format!(" raddr {} rport {}", addr, port));
        }

        attr
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_gateway_lifecycle() {
        let config = WebRtcConfig::default();
        let gateway = WebRtcGateway::new(config);

        gateway.start().await.unwrap();
        assert!(gateway.health_check().await);

        gateway.stop().await;
        assert!(!gateway.health_check().await);
    }
}
