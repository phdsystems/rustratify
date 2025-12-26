//! Media handling layer for CustomSipProvider.
//!
//! This module manages RTP sessions, audio codecs, DTMF handling, and recording.

pub mod codecs;
pub mod dtmf;
pub mod recorder;
pub mod rtp;

use super::config::MediaConfig;
use super::backend::SessionDescription;
use pbx_spi::{AudioSource, DtmfInputConfig, ProviderError, ProviderResult};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU16, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Manages media sessions for all active calls.
pub struct MediaManager {
    /// Configuration.
    config: MediaConfig,
    /// Active RTP sessions by session ID.
    sessions: RwLock<HashMap<String, Arc<RtpSession>>>,
    /// Port allocator.
    port_allocator: PortAllocator,
    /// Session counter.
    session_counter: AtomicU64,
    /// Running state.
    running: std::sync::atomic::AtomicBool,
}

impl MediaManager {
    /// Create a new media manager.
    pub fn new(config: &MediaConfig) -> ProviderResult<Self> {
        Ok(Self {
            config: config.clone(),
            sessions: RwLock::new(HashMap::new()),
            port_allocator: PortAllocator::new(config.rtp_port_start, config.rtp_port_end),
            session_counter: AtomicU64::new(0),
            running: std::sync::atomic::AtomicBool::new(false),
        })
    }

    /// Start the media manager.
    pub async fn start(&self) -> ProviderResult<()> {
        self.running
            .store(true, std::sync::atomic::Ordering::SeqCst);
        tracing::info!("Media manager started");
        Ok(())
    }

    /// Stop the media manager.
    pub async fn stop(&self) {
        self.running
            .store(false, std::sync::atomic::Ordering::SeqCst);

        // Clean up all sessions
        let mut sessions = self.sessions.write().await;
        for (id, session) in sessions.drain() {
            tracing::debug!(session_id = %id, "Cleaning up RTP session");
            session.stop().await;
        }

        tracing::info!("Media manager stopped");
    }

    /// Create a new RTP session.
    pub async fn create_session(&self) -> ProviderResult<Arc<RtpSession>> {
        let id = self.session_counter.fetch_add(1, Ordering::SeqCst);
        let session_id = format!("rtp-{}", id);

        let rtp_port = self
            .port_allocator
            .allocate()
            .ok_or_else(|| ProviderError::ResourceExhausted("No RTP ports available".to_string()))?;

        let rtcp_port = rtp_port + 1;

        let session = Arc::new(RtpSession::new(
            session_id.clone(),
            rtp_port,
            rtcp_port,
            &self.config,
        )?);

        {
            let mut sessions = self.sessions.write().await;
            sessions.insert(session_id, session.clone());
        }

        Ok(session)
    }

    /// Destroy an RTP session.
    pub async fn destroy_session(&self, session: Arc<RtpSession>) {
        let session_id = session.id().to_string();

        {
            let mut sessions = self.sessions.write().await;
            sessions.remove(&session_id);
        }

        self.port_allocator.release(session.rtp_port());
        session.stop().await;
    }

    /// Build an SDP offer for a session.
    pub fn build_sdp_offer(
        &self,
        session: &RtpSession,
        config: &MediaConfig,
    ) -> ProviderResult<SessionDescription> {
        let local_ip = "0.0.0.0"; // Will be replaced with actual IP
        let sdp = self.build_sdp(session, local_ip, config);
        Ok(SessionDescription::from_raw(sdp))
    }

    /// Build an SDP answer for a session.
    pub fn build_sdp_answer(
        &self,
        session: &RtpSession,
        config: &MediaConfig,
    ) -> ProviderResult<SessionDescription> {
        let local_ip = "0.0.0.0";
        let sdp = self.build_sdp(session, local_ip, config);
        Ok(SessionDescription::from_raw(sdp))
    }

    /// Build a hold SDP (sendonly or c=0.0.0.0).
    pub fn build_hold_sdp(&self) -> ProviderResult<SessionDescription> {
        let sdp = "v=0\r\n\
                   o=- 0 0 IN IP4 0.0.0.0\r\n\
                   s=-\r\n\
                   c=IN IP4 0.0.0.0\r\n\
                   t=0 0\r\n\
                   m=audio 0 RTP/AVP 0\r\n\
                   a=sendonly\r\n";
        Ok(SessionDescription::from_raw(sdp))
    }

    /// Prepare audio for playback.
    pub async fn prepare_audio(&self, source: &AudioSource) -> ProviderResult<AudioStream> {
        match source {
            AudioSource::File(path) => {
                // Load audio file
                Ok(AudioStream::new_from_file(path))
            }
            AudioSource::Url(url) => {
                // Fetch and decode audio
                Ok(AudioStream::new_from_url(url))
            }
            AudioSource::Tts { text, voice } => {
                // Generate TTS audio
                Ok(AudioStream::new_from_tts(text, voice.as_deref()))
            }
            AudioSource::Silence(duration) => {
                // Generate silence
                Ok(AudioStream::new_silence(*duration))
            }
            AudioSource::Dtmf(sequence) => {
                // Generate DTMF tones
                Ok(AudioStream::new_from_dtmf(sequence))
            }
            AudioSource::SystemPrompt(name) => {
                // Load system prompt
                Ok(AudioStream::new_from_system_prompt(name))
            }
        }
    }

    /// Start audio playback on a session.
    pub async fn play(
        &self,
        session: &RtpSession,
        audio: AudioStream,
    ) -> ProviderResult<String> {
        let playback_id = format!("playback-{}", uuid_simple());
        session.start_playback(&playback_id, audio).await?;
        Ok(playback_id)
    }

    /// Stop audio playback.
    pub async fn stop_playback(
        &self,
        session: &RtpSession,
        playback_id: &str,
    ) -> ProviderResult<()> {
        session.stop_playback(playback_id).await
    }

    /// Collect DTMF using RFC 2833.
    pub async fn collect_dtmf_rfc2833(
        &self,
        session: &RtpSession,
        config: &DtmfInputConfig,
    ) -> ProviderResult<String> {
        session.collect_dtmf(config).await
    }

    /// Collect DTMF using in-band detection.
    pub async fn collect_dtmf_inband(
        &self,
        session: &RtpSession,
        config: &DtmfInputConfig,
    ) -> ProviderResult<String> {
        // In-band DTMF detection requires DSP
        session.collect_dtmf(config).await
    }

    /// Send DTMF using RFC 2833.
    pub async fn send_dtmf_rfc2833(
        &self,
        session: &RtpSession,
        digits: &str,
    ) -> ProviderResult<()> {
        session.send_dtmf(digits).await
    }

    /// Send DTMF using in-band tones.
    pub async fn send_dtmf_inband(
        &self,
        session: &RtpSession,
        digits: &str,
    ) -> ProviderResult<()> {
        session.send_dtmf(digits).await
    }

    /// Start recording a session.
    pub async fn start_recording(&self, session: &RtpSession) -> ProviderResult<String> {
        let recording_id = format!("rec-{}", uuid_simple());
        session.start_recording(&recording_id).await?;
        Ok(recording_id)
    }

    /// Stop recording a session.
    pub async fn stop_recording(
        &self,
        session: &RtpSession,
        recording_id: &str,
    ) -> ProviderResult<()> {
        session.stop_recording(recording_id).await
    }

    /// Perform health check.
    pub async fn health_check(&self) -> bool {
        self.running.load(std::sync::atomic::Ordering::SeqCst)
    }

    fn build_sdp(&self, session: &RtpSession, local_ip: &str, config: &MediaConfig) -> String {
        let mut sdp = String::new();
        sdp.push_str("v=0\r\n");
        sdp.push_str(&format!(
            "o=- {} {} IN IP4 {}\r\n",
            session.session_id(),
            session.session_version(),
            local_ip
        ));
        sdp.push_str("s=-\r\n");
        sdp.push_str(&format!("c=IN IP4 {}\r\n", local_ip));
        sdp.push_str("t=0 0\r\n");

        // Audio media line
        let payload_types: Vec<String> = config
            .codecs
            .iter()
            .map(|c| c.payload_type.to_string())
            .collect();
        sdp.push_str(&format!(
            "m=audio {} RTP/AVP {}\r\n",
            session.rtp_port(),
            payload_types.join(" ")
        ));

        // Codec attributes
        for codec in &config.codecs {
            sdp.push_str(&format!(
                "a=rtpmap:{} {}/{}{}\r\n",
                codec.payload_type,
                codec.name,
                codec.clock_rate,
                if codec.channels > 1 {
                    format!("/{}", codec.channels)
                } else {
                    String::new()
                }
            ));
            if let Some(fmtp) = &codec.fmtp {
                sdp.push_str(&format!("a=fmtp:{} {}\r\n", codec.payload_type, fmtp));
            }
        }

        sdp.push_str(&format!("a=ptime:{}\r\n", config.ptime_ms));
        sdp.push_str("a=sendrecv\r\n");

        if config.srtp_enabled {
            // Add SRTP crypto attribute
            sdp.push_str("a=crypto:1 AES_CM_128_HMAC_SHA1_80 inline:XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX\r\n");
        }

        sdp
    }
}

/// Port allocator for RTP sessions.
struct PortAllocator {
    start: u16,
    end: u16,
    next: AtomicU16,
    allocated: std::sync::RwLock<std::collections::HashSet<u16>>,
}

impl PortAllocator {
    fn new(start: u16, end: u16) -> Self {
        Self {
            start,
            end,
            next: AtomicU16::new(start),
            allocated: std::sync::RwLock::new(std::collections::HashSet::new()),
        }
    }

    fn allocate(&self) -> Option<u16> {
        // Simple round-robin allocation (even ports only for RTP)
        let mut attempts = 0;
        let max_attempts = (self.end - self.start) / 2;

        while attempts < max_attempts {
            let port = self.next.fetch_add(2, Ordering::SeqCst);
            if port >= self.end {
                self.next.store(self.start, Ordering::SeqCst);
                continue;
            }

            // Ensure even port for RTP
            let port = if !port.is_multiple_of(2) { port + 1 } else { port };

            if port < self.end {
                let mut allocated = self.allocated.write().unwrap();
                if !allocated.contains(&port) {
                    allocated.insert(port);
                    return Some(port);
                }
            }

            attempts += 1;
        }

        None
    }

    fn release(&self, port: u16) {
        let mut allocated = self.allocated.write().unwrap();
        allocated.remove(&port);
    }
}

/// RTP session for a single call.
#[derive(Debug)]
#[allow(dead_code)]
pub struct RtpSession {
    id: String,
    rtp_port: u16,
    rtcp_port: u16,
    session_id: u64,
    session_version: AtomicU32,
    remote_addr: RwLock<Option<SocketAddr>>,
    ssrc: u32,
    sequence: AtomicU16,
    timestamp: AtomicU32,
    running: std::sync::atomic::AtomicBool,
    dtmf_buffer: RwLock<Vec<char>>,
}

impl RtpSession {
    fn new(id: String, rtp_port: u16, rtcp_port: u16, _config: &MediaConfig) -> ProviderResult<Self> {
        Ok(Self {
            id,
            rtp_port,
            rtcp_port,
            session_id: rand_u64(),
            session_version: AtomicU32::new(1),
            remote_addr: RwLock::new(None),
            ssrc: rand_u32(),
            sequence: AtomicU16::new(0),
            timestamp: AtomicU32::new(0),
            running: std::sync::atomic::AtomicBool::new(true),
            dtmf_buffer: RwLock::new(Vec::new()),
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn rtp_port(&self) -> u16 {
        self.rtp_port
    }

    pub fn rtcp_port(&self) -> u16 {
        self.rtcp_port
    }

    pub fn session_id(&self) -> u64 {
        self.session_id
    }

    pub fn session_version(&self) -> u32 {
        self.session_version.load(Ordering::SeqCst)
    }

    pub fn increment_version(&self) -> u32 {
        self.session_version.fetch_add(1, Ordering::SeqCst)
    }

    pub async fn set_remote_addr(&self, addr: SocketAddr) {
        *self.remote_addr.write().await = Some(addr);
    }

    pub async fn start_playback(&self, _playback_id: &str, _audio: AudioStream) -> ProviderResult<()> {
        // TODO: Implement audio playback
        Ok(())
    }

    pub async fn stop_playback(&self, _playback_id: &str) -> ProviderResult<()> {
        // TODO: Implement playback stopping
        Ok(())
    }

    pub async fn collect_dtmf(&self, config: &DtmfInputConfig) -> ProviderResult<String> {
        // TODO: Implement DTMF collection with timeout
        let buffer = self.dtmf_buffer.read().await;
        Ok(buffer.iter().take(config.max_digits).collect())
    }

    pub async fn send_dtmf(&self, digits: &str) -> ProviderResult<()> {
        // TODO: Implement RFC 2833 DTMF sending
        tracing::debug!(digits = %digits, "Sending DTMF");
        Ok(())
    }

    pub async fn start_recording(&self, _recording_id: &str) -> ProviderResult<()> {
        // TODO: Implement recording
        Ok(())
    }

    pub async fn stop_recording(&self, _recording_id: &str) -> ProviderResult<()> {
        // TODO: Implement recording stop
        Ok(())
    }

    pub async fn stop(&self) {
        self.running
            .store(false, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Audio stream for playback.
#[allow(dead_code)]
pub struct AudioStream {
    source_type: AudioStreamType,
}

#[allow(dead_code)]
enum AudioStreamType {
    File(String),
    Url(String),
    Tts { text: String, voice: Option<String> },
    Silence(std::time::Duration),
    Dtmf(Vec<char>),
    SystemPrompt(String),
}

impl AudioStream {
    fn new_from_file(path: &str) -> Self {
        Self {
            source_type: AudioStreamType::File(path.to_string()),
        }
    }

    fn new_from_url(url: &str) -> Self {
        Self {
            source_type: AudioStreamType::Url(url.to_string()),
        }
    }

    fn new_from_tts(text: &str, voice: Option<&str>) -> Self {
        Self {
            source_type: AudioStreamType::Tts {
                text: text.to_string(),
                voice: voice.map(String::from),
            },
        }
    }

    fn new_silence(duration: std::time::Duration) -> Self {
        Self {
            source_type: AudioStreamType::Silence(duration),
        }
    }

    fn new_from_dtmf(sequence: &pbx_spi::DtmfSequence) -> Self {
        Self {
            source_type: AudioStreamType::Dtmf(sequence.0.iter().map(|t| t.to_char()).collect()),
        }
    }

    fn new_from_system_prompt(name: &str) -> Self {
        Self {
            source_type: AudioStreamType::SystemPrompt(name.to_string()),
        }
    }
}

// Simple UUID-like generator
fn uuid_simple() -> String {
    format!("{:016x}", rand_u64())
}

fn rand_u64() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    (now as u64) ^ (std::process::id() as u64)
}

fn rand_u32() -> u32 {
    (rand_u64() & 0xFFFFFFFF) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_media_manager_creation() {
        let config = MediaConfig::default();
        let manager = MediaManager::new(&config).unwrap();
        manager.start().await.unwrap();
        assert!(manager.health_check().await);
        manager.stop().await;
    }

    #[tokio::test]
    async fn test_session_creation() {
        let config = MediaConfig::default();
        let manager = MediaManager::new(&config).unwrap();
        manager.start().await.unwrap();

        let session = manager.create_session().await.unwrap();
        assert!(session.rtp_port() >= 10000);
        assert!(session.rtp_port() < 20000);
        assert_eq!(session.rtcp_port(), session.rtp_port() + 1);

        manager.destroy_session(session).await;
        manager.stop().await;
    }
}
