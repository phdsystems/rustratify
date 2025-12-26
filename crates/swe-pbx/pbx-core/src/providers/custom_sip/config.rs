//! Extended configuration for CustomSipProvider.
//!
//! This module provides additional configuration beyond the base `CustomSipConfig`
//! from pbx-spi, including media settings, WebRTC configuration, and retry policies.

use super::backend::{SipBackendConfig, SipBackendType, SipTransportType};
use pbx_spi::{CustomSipConfig, ProviderConfig, SipTransport};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use typed_builder::TypedBuilder;

// -----------------------------------------------------------------------------
// Extended SIP Configuration
// -----------------------------------------------------------------------------

/// Extended configuration for CustomSipProvider.
///
/// Combines the base SIP configuration with media, WebRTC, and resilience settings.
#[derive(Debug, Clone, Default, TypedBuilder, Serialize, Deserialize)]
pub struct ExtendedSipConfig {
    /// Base SIP configuration (from pbx-spi).
    #[builder(setter(into))]
    pub base: CustomSipConfig,

    /// Preferred SIP backend implementation.
    #[serde(default)]
    #[builder(default)]
    pub preferred_backend: SipBackendType,

    /// Media/RTP configuration.
    #[serde(default)]
    #[builder(default)]
    pub media: MediaConfig,

    /// WebRTC gateway configuration (optional).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[builder(default, setter(strip_option))]
    pub webrtc: Option<WebRtcConfig>,

    /// Retry/resilience configuration.
    #[serde(default)]
    #[builder(default)]
    pub retry: RetrySettings,

    /// Health check configuration.
    #[serde(default)]
    #[builder(default)]
    pub health: HealthConfig,
}

impl ExtendedSipConfig {
    /// Convert to backend-specific configuration.
    pub fn to_backend_config(&self) -> SipBackendConfig {
        SipBackendConfig {
            host: self.base.sip_host.clone(),
            port: self.base.sip_port,
            transport: convert_transport(self.base.transport),
            username: self.base.username.clone(),
            password: self.base.password.clone(),
            realm: self.base.realm.clone(),
            local_port: None,
            user_agent: format!("swe-pbx/{}", env!("CARGO_PKG_VERSION")),
            register_expires: 3600,
            verify_certificates: true,
        }
    }

    /// Get the base provider config.
    pub fn provider_config(&self) -> &ProviderConfig {
        &self.base.provider
    }
}


// -----------------------------------------------------------------------------
// Media Configuration
// -----------------------------------------------------------------------------

/// Media/RTP configuration for call audio.
#[derive(Debug, Clone, TypedBuilder, Serialize, Deserialize)]
pub struct MediaConfig {
    /// Start of RTP port range.
    #[serde(default = "default_rtp_port_start")]
    #[builder(default = default_rtp_port_start())]
    pub rtp_port_start: u16,

    /// End of RTP port range.
    #[serde(default = "default_rtp_port_end")]
    #[builder(default = default_rtp_port_end())]
    pub rtp_port_end: u16,

    /// Preferred audio codecs in priority order.
    #[serde(default = "default_codecs")]
    #[builder(default = default_codecs())]
    pub codecs: Vec<AudioCodec>,

    /// Enable SRTP for media encryption.
    #[serde(default)]
    #[builder(default = false)]
    pub srtp_enabled: bool,

    /// SRTP key exchange method.
    #[serde(default)]
    #[builder(default)]
    pub srtp_key_method: SrtpKeyMethod,

    /// DTMF transmission mode.
    #[serde(default)]
    #[builder(default)]
    pub dtmf_mode: DtmfMode,

    /// Jitter buffer size in milliseconds.
    #[serde(default = "default_jitter_buffer")]
    #[builder(default = default_jitter_buffer())]
    pub jitter_buffer_ms: u32,

    /// Packet time in milliseconds (ptime).
    #[serde(default = "default_ptime")]
    #[builder(default = default_ptime())]
    pub ptime_ms: u32,

    /// Enable silence suppression (VAD).
    #[serde(default)]
    #[builder(default = false)]
    pub silence_suppression: bool,

    /// Recording output directory.
    #[serde(default)]
    #[builder(default, setter(strip_option, into))]
    pub recording_path: Option<String>,
}

fn default_rtp_port_start() -> u16 {
    10000
}

fn default_rtp_port_end() -> u16 {
    20000
}

fn default_jitter_buffer() -> u32 {
    60
}

fn default_ptime() -> u32 {
    20
}

fn default_codecs() -> Vec<AudioCodec> {
    vec![
        AudioCodec::pcmu(),
        AudioCodec::pcma(),
        AudioCodec::telephone_event(),
    ]
}

impl Default for MediaConfig {
    fn default() -> Self {
        Self {
            rtp_port_start: default_rtp_port_start(),
            rtp_port_end: default_rtp_port_end(),
            codecs: default_codecs(),
            srtp_enabled: false,
            srtp_key_method: SrtpKeyMethod::default(),
            dtmf_mode: DtmfMode::default(),
            jitter_buffer_ms: default_jitter_buffer(),
            ptime_ms: default_ptime(),
            silence_suppression: false,
            recording_path: None,
        }
    }
}

/// Audio codec specification.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AudioCodec {
    /// Codec name (e.g., "PCMU", "opus").
    pub name: String,
    /// RTP payload type.
    pub payload_type: u8,
    /// Clock rate in Hz.
    pub clock_rate: u32,
    /// Number of channels.
    pub channels: u8,
    /// Format parameters (codec-specific).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fmtp: Option<String>,
}

impl AudioCodec {
    /// G.711 u-law (PCMU).
    pub fn pcmu() -> Self {
        Self {
            name: "PCMU".to_string(),
            payload_type: 0,
            clock_rate: 8000,
            channels: 1,
            fmtp: None,
        }
    }

    /// G.711 A-law (PCMA).
    pub fn pcma() -> Self {
        Self {
            name: "PCMA".to_string(),
            payload_type: 8,
            clock_rate: 8000,
            channels: 1,
            fmtp: None,
        }
    }

    /// Opus codec.
    pub fn opus() -> Self {
        Self {
            name: "opus".to_string(),
            payload_type: 111,
            clock_rate: 48000,
            channels: 2,
            fmtp: Some("minptime=10;useinbandfec=1".to_string()),
        }
    }

    /// Telephone event (RFC 2833 DTMF).
    pub fn telephone_event() -> Self {
        Self {
            name: "telephone-event".to_string(),
            payload_type: 101,
            clock_rate: 8000,
            channels: 1,
            fmtp: Some("0-16".to_string()),
        }
    }

    /// G.729 codec.
    pub fn g729() -> Self {
        Self {
            name: "G729".to_string(),
            payload_type: 18,
            clock_rate: 8000,
            channels: 1,
            fmtp: Some("annexb=no".to_string()),
        }
    }
}

/// DTMF transmission mode.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DtmfMode {
    /// RFC 2833 RTP telephone-event (recommended).
    #[default]
    Rfc2833,
    /// In-band audio tones.
    Inband,
    /// SIP INFO method.
    SipInfo,
}

/// SRTP key exchange method.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SrtpKeyMethod {
    /// SDP Security Descriptions (RFC 4568).
    #[default]
    Sdes,
    /// DTLS-SRTP (RFC 5764).
    DtlsSrtp,
}

// -----------------------------------------------------------------------------
// WebRTC Configuration
// -----------------------------------------------------------------------------

/// WebRTC gateway configuration for browser-based endpoints.
#[derive(Debug, Clone, TypedBuilder, Serialize, Deserialize)]
pub struct WebRtcConfig {
    /// STUN server URLs.
    #[serde(default = "default_stun_servers")]
    #[builder(default = default_stun_servers())]
    pub stun_servers: Vec<String>,

    /// TURN server configurations.
    #[serde(default)]
    #[builder(default)]
    pub turn_servers: Vec<TurnServer>,

    /// ICE candidate gathering timeout.
    #[serde(with = "humantime_serde", default = "default_ice_timeout")]
    #[builder(default = default_ice_timeout())]
    pub ice_timeout: Duration,

    /// Enable ICE trickling.
    #[serde(default = "default_ice_trickle")]
    #[builder(default = default_ice_trickle())]
    pub ice_trickle: bool,

    /// Preferred ICE candidate types.
    #[serde(default)]
    #[builder(default)]
    pub ice_candidate_types: Vec<IceCandidateType>,

    /// Enable BUNDLE (multiplex media on single port).
    #[serde(default = "default_bundle")]
    #[builder(default = default_bundle())]
    pub bundle: bool,

    /// Enable RTCP multiplexing.
    #[serde(default = "default_rtcp_mux")]
    #[builder(default = default_rtcp_mux())]
    pub rtcp_mux: bool,
}

fn default_stun_servers() -> Vec<String> {
    vec![
        "stun:stun.l.google.com:19302".to_string(),
        "stun:stun1.l.google.com:19302".to_string(),
    ]
}

fn default_ice_timeout() -> Duration {
    Duration::from_secs(10)
}

fn default_ice_trickle() -> bool {
    true
}

fn default_bundle() -> bool {
    true
}

fn default_rtcp_mux() -> bool {
    true
}

impl Default for WebRtcConfig {
    fn default() -> Self {
        Self {
            stun_servers: default_stun_servers(),
            turn_servers: Vec::new(),
            ice_timeout: default_ice_timeout(),
            ice_trickle: default_ice_trickle(),
            ice_candidate_types: Vec::new(),
            bundle: default_bundle(),
            rtcp_mux: default_rtcp_mux(),
        }
    }
}

/// TURN server configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnServer {
    /// TURN server URL (e.g., "turn:turn.example.com:3478").
    pub url: String,
    /// Authentication username.
    pub username: String,
    /// Authentication credential/password.
    pub credential: String,
    /// Credential type (usually "password").
    #[serde(default = "default_credential_type")]
    pub credential_type: String,
}

fn default_credential_type() -> String {
    "password".to_string()
}

/// ICE candidate type preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IceCandidateType {
    Host,
    Srflx,
    Prflx,
    Relay,
}

// -----------------------------------------------------------------------------
// Retry/Resilience Configuration
// -----------------------------------------------------------------------------

/// Retry and resilience settings.
#[derive(Debug, Clone, TypedBuilder, Serialize, Deserialize)]
pub struct RetrySettings {
    /// Maximum number of retry attempts.
    #[serde(default = "default_max_retries")]
    #[builder(default = default_max_retries())]
    pub max_retries: u32,

    /// Initial retry delay.
    #[serde(with = "humantime_serde", default = "default_retry_delay")]
    #[builder(default = default_retry_delay())]
    pub initial_delay: Duration,

    /// Maximum retry delay.
    #[serde(with = "humantime_serde", default = "default_max_delay")]
    #[builder(default = default_max_delay())]
    pub max_delay: Duration,

    /// Backoff multiplier.
    #[serde(default = "default_backoff_multiplier")]
    #[builder(default = default_backoff_multiplier())]
    pub backoff_multiplier: f64,

    /// Add jitter to retry delays.
    #[serde(default = "default_jitter")]
    #[builder(default = default_jitter())]
    pub jitter: bool,

    /// Connection timeout.
    #[serde(with = "humantime_serde", default = "default_connect_timeout")]
    #[builder(default = default_connect_timeout())]
    pub connect_timeout: Duration,

    /// Operation timeout.
    #[serde(with = "humantime_serde", default = "default_operation_timeout")]
    #[builder(default = default_operation_timeout())]
    pub operation_timeout: Duration,
}

fn default_max_retries() -> u32 {
    3
}

fn default_retry_delay() -> Duration {
    Duration::from_secs(1)
}

fn default_max_delay() -> Duration {
    Duration::from_secs(30)
}

fn default_backoff_multiplier() -> f64 {
    2.0
}

fn default_jitter() -> bool {
    true
}

fn default_connect_timeout() -> Duration {
    Duration::from_secs(10)
}

fn default_operation_timeout() -> Duration {
    Duration::from_secs(30)
}

impl Default for RetrySettings {
    fn default() -> Self {
        Self {
            max_retries: default_max_retries(),
            initial_delay: default_retry_delay(),
            max_delay: default_max_delay(),
            backoff_multiplier: default_backoff_multiplier(),
            jitter: default_jitter(),
            connect_timeout: default_connect_timeout(),
            operation_timeout: default_operation_timeout(),
        }
    }
}

// -----------------------------------------------------------------------------
// Health Check Configuration
// -----------------------------------------------------------------------------

/// Health check configuration.
#[derive(Debug, Clone, TypedBuilder, Serialize, Deserialize)]
pub struct HealthConfig {
    /// Health check interval.
    #[serde(with = "humantime_serde", default = "default_health_interval")]
    #[builder(default = default_health_interval())]
    pub interval: Duration,

    /// Health check timeout.
    #[serde(with = "humantime_serde", default = "default_health_timeout")]
    #[builder(default = default_health_timeout())]
    pub timeout: Duration,

    /// Number of failed checks before marking unhealthy.
    #[serde(default = "default_failure_threshold")]
    #[builder(default = default_failure_threshold())]
    pub failure_threshold: u32,

    /// Number of successful checks before marking healthy.
    #[serde(default = "default_success_threshold")]
    #[builder(default = default_success_threshold())]
    pub success_threshold: u32,

    /// Enable registration health checks.
    #[serde(default = "default_check_registration")]
    #[builder(default = default_check_registration())]
    pub check_registration: bool,
}

fn default_health_interval() -> Duration {
    Duration::from_secs(30)
}

fn default_health_timeout() -> Duration {
    Duration::from_secs(5)
}

fn default_failure_threshold() -> u32 {
    3
}

fn default_success_threshold() -> u32 {
    1
}

fn default_check_registration() -> bool {
    true
}

impl Default for HealthConfig {
    fn default() -> Self {
        Self {
            interval: default_health_interval(),
            timeout: default_health_timeout(),
            failure_threshold: default_failure_threshold(),
            success_threshold: default_success_threshold(),
            check_registration: default_check_registration(),
        }
    }
}

// -----------------------------------------------------------------------------
// Helper Functions
// -----------------------------------------------------------------------------

/// Convert pbx-spi SipTransport to backend SipTransportType.
fn convert_transport(transport: SipTransport) -> SipTransportType {
    match transport {
        SipTransport::Udp => SipTransportType::Udp,
        SipTransport::Tcp => SipTransportType::Tcp,
        SipTransport::Tls => SipTransportType::Tls,
        SipTransport::Ws => SipTransportType::Ws,
        SipTransport::Wss => SipTransportType::Wss,
    }
}

// Humantime serde module
mod humantime_serde {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::time::Duration;

    pub fn serialize<S>(duration: &Duration, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let s = humantime::format_duration(*duration).to_string();
        s.serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Duration, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        humantime::parse_duration(&s).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extended_config_default() {
        let config = ExtendedSipConfig::default();
        assert_eq!(config.media.rtp_port_start, 10000);
        assert_eq!(config.media.rtp_port_end, 20000);
        assert!(!config.media.srtp_enabled);
    }

    #[test]
    fn test_media_config_builder() {
        let media = MediaConfig::builder()
            .rtp_port_start(20000)
            .rtp_port_end(30000)
            .srtp_enabled(true)
            .build();

        assert_eq!(media.rtp_port_start, 20000);
        assert!(media.srtp_enabled);
    }

    #[test]
    fn test_audio_codec_presets() {
        let pcmu = AudioCodec::pcmu();
        assert_eq!(pcmu.name, "PCMU");
        assert_eq!(pcmu.payload_type, 0);
        assert_eq!(pcmu.clock_rate, 8000);

        let opus = AudioCodec::opus();
        assert_eq!(opus.name, "opus");
        assert_eq!(opus.payload_type, 111);
        assert_eq!(opus.clock_rate, 48000);
    }

    #[test]
    fn test_webrtc_config_default() {
        let config = WebRtcConfig::default();
        assert!(!config.stun_servers.is_empty());
        assert!(config.ice_trickle);
        assert!(config.bundle);
    }

    #[test]
    fn test_retry_settings_default() {
        let settings = RetrySettings::default();
        assert_eq!(settings.max_retries, 3);
        assert!(settings.jitter);
    }

    #[test]
    fn test_to_backend_config() {
        let config = ExtendedSipConfig::builder()
            .base(
                CustomSipConfig::builder()
                    .sip_host("sip.example.com")
                    .sip_port(5061)
                    .transport(SipTransport::Tls)
                    .build(),
            )
            .build();

        let backend_config = config.to_backend_config();
        assert_eq!(backend_config.host, "sip.example.com");
        assert_eq!(backend_config.port, 5061);
        assert!(backend_config.transport.is_secure());
    }
}
