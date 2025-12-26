//! SDP transformation between SIP and WebRTC.
//!
//! Handles the differences in SDP format between traditional SIP and WebRTC.

use super::super::config::WebRtcConfig;
use pbx_spi::ProviderResult;

/// Transform SIP SDP to WebRTC-compatible SDP.
///
/// Key transformations:
/// - Add ICE credentials (ufrag, pwd)
/// - Add DTLS fingerprint
/// - Add rtcp-mux
/// - Add BUNDLE if multiple media lines
pub fn transform_sip_to_webrtc(sip_sdp: &str, config: &WebRtcConfig) -> ProviderResult<String> {
    let lines: Vec<String> = sip_sdp.lines().map(String::from).collect();
    let mut result = Vec::new();
    let mut in_media = false;

    for line in &lines {
        result.push(line.clone());

        // Add WebRTC-specific attributes after session-level lines
        if line.starts_with("t=") {
            // Add BUNDLE group if configured
            if config.bundle {
                result.push("a=group:BUNDLE audio".to_string());
            }
            // Add ICE options
            result.push("a=ice-options:trickle".to_string());
        }

        // Add per-media attributes
        if line.starts_with("m=") {
            in_media = true;
        }

        if in_media && line.starts_with("a=") && !line.starts_with("a=rtpmap") {
            // Add ICE credentials (would be generated dynamically)
            if !has_attribute(&result, "ice-ufrag") {
                result.push(format!("a=ice-ufrag:{}", generate_ice_ufrag()));
                result.push(format!("a=ice-pwd:{}", generate_ice_pwd()));
            }

            // Add DTLS fingerprint
            if !has_attribute(&result, "fingerprint") {
                result.push("a=fingerprint:sha-256 00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00".to_string());
                result.push("a=setup:actpass".to_string());
            }

            // Add rtcp-mux if configured
            if config.rtcp_mux && !has_attribute(&result, "rtcp-mux") {
                result.push("a=rtcp-mux".to_string());
            }
        }
    }

    Ok(result.join("\r\n") + "\r\n")
}

/// Transform WebRTC SDP to SIP-compatible SDP.
///
/// Key transformations:
/// - Remove ICE-specific attributes if not needed
/// - Remove DTLS fingerprint
/// - Simplify for traditional SIP endpoints
pub fn transform_webrtc_to_sip(webrtc_sdp: &str) -> ProviderResult<String> {
    let mut result = Vec::new();

    for line in webrtc_sdp.lines() {
        // Skip WebRTC-only attributes
        if line.starts_with("a=ice-ufrag") ||
           line.starts_with("a=ice-pwd") ||
           line.starts_with("a=ice-options") ||
           line.starts_with("a=fingerprint") ||
           line.starts_with("a=setup") ||
           line.starts_with("a=candidate") ||
           line.starts_with("a=end-of-candidates") ||
           line.starts_with("a=group:BUNDLE") ||
           line.starts_with("a=mid:") ||
           line.starts_with("a=msid") ||
           line.starts_with("a=ssrc") ||
           line.starts_with("a=rtcp-rsize")
        {
            continue;
        }

        // Keep rtcp-mux as it's commonly supported
        result.push(line.to_string());
    }

    Ok(result.join("\r\n") + "\r\n")
}

/// Check if SDP has a specific attribute.
fn has_attribute(lines: &[String], attr: &str) -> bool {
    let prefix = format!("a={}:", attr);
    let simple = format!("a={}", attr);
    lines.iter().any(|l| l.starts_with(&prefix) || l == &simple)
}

/// Generate random ICE ufrag (4-256 chars).
fn generate_ice_ufrag() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{:08x}", (now as u32) ^ 0xDEADBEEF)
}

/// Generate random ICE password (22-256 chars).
fn generate_ice_pwd() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{:016x}{:08x}", now as u64, (now >> 64) as u32)
}

/// Parse ICE candidate from SDP attribute.
pub fn parse_ice_candidate(line: &str) -> Option<super::IceCandidate> {
    // Format: candidate:foundation component protocol priority address port typ type [raddr address] [rport port]
    let content = line.strip_prefix("a=candidate:")
        .or_else(|| line.strip_prefix("candidate:"))?;

    let parts: Vec<&str> = content.split_whitespace().collect();
    if parts.len() < 8 {
        return None;
    }

    let mut candidate = super::IceCandidate {
        foundation: parts[0].to_string(),
        component: parts[1].parse().ok()?,
        protocol: parts[2].to_string(),
        priority: parts[3].parse().ok()?,
        address: parts[4].to_string(),
        port: parts[5].parse().ok()?,
        candidate_type: parts[7].to_string(), // After "typ"
        related_address: None,
        related_port: None,
    };

    // Parse optional raddr/rport
    let mut i = 8;
    while i < parts.len() {
        match parts[i] {
            "raddr" if i + 1 < parts.len() => {
                candidate.related_address = Some(parts[i + 1].to_string());
                i += 2;
            }
            "rport" if i + 1 < parts.len() => {
                candidate.related_port = parts[i + 1].parse().ok();
                i += 2;
            }
            _ => i += 1,
        }
    }

    Some(candidate)
}

/// Extract media info from SDP.
pub struct SdpMediaInfo {
    pub media_type: String,
    pub port: u16,
    pub protocol: String,
    pub formats: Vec<String>,
}

/// Parse media line from SDP.
pub fn parse_media_line(line: &str) -> Option<SdpMediaInfo> {
    let content = line.strip_prefix("m=")?;
    let parts: Vec<&str> = content.split_whitespace().collect();
    if parts.len() < 4 {
        return None;
    }

    Some(SdpMediaInfo {
        media_type: parts[0].to_string(),
        port: parts[1].parse().ok()?,
        protocol: parts[2].to_string(),
        formats: parts[3..].iter().map(|s| s.to_string()).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sip_to_webrtc_transform() {
        let sip_sdp = "v=0\r\n\
                       o=- 0 0 IN IP4 192.168.1.1\r\n\
                       s=-\r\n\
                       c=IN IP4 192.168.1.1\r\n\
                       t=0 0\r\n\
                       m=audio 10000 RTP/AVP 0 8 101\r\n\
                       a=rtpmap:0 PCMU/8000\r\n\
                       a=rtpmap:8 PCMA/8000\r\n\
                       a=rtpmap:101 telephone-event/8000\r\n\
                       a=sendrecv\r\n";

        let config = WebRtcConfig::default();
        let webrtc_sdp = transform_sip_to_webrtc(sip_sdp, &config).unwrap();

        assert!(webrtc_sdp.contains("a=ice-ufrag:"));
        assert!(webrtc_sdp.contains("a=ice-pwd:"));
        assert!(webrtc_sdp.contains("a=rtcp-mux"));
    }

    #[test]
    fn test_webrtc_to_sip_transform() {
        let webrtc_sdp = "v=0\r\n\
                          o=- 0 0 IN IP4 0.0.0.0\r\n\
                          s=-\r\n\
                          t=0 0\r\n\
                          a=group:BUNDLE audio\r\n\
                          m=audio 9 UDP/TLS/RTP/SAVPF 111\r\n\
                          a=ice-ufrag:abcd\r\n\
                          a=ice-pwd:efgh1234567890123456\r\n\
                          a=fingerprint:sha-256 AA:BB:CC\r\n\
                          a=setup:actpass\r\n\
                          a=rtpmap:111 opus/48000/2\r\n\
                          a=rtcp-mux\r\n\
                          a=candidate:1 1 UDP 2130706431 192.168.1.1 54321 typ host\r\n";

        let sip_sdp = transform_webrtc_to_sip(webrtc_sdp).unwrap();

        assert!(!sip_sdp.contains("a=ice-ufrag"));
        assert!(!sip_sdp.contains("a=fingerprint"));
        assert!(!sip_sdp.contains("a=candidate"));
        assert!(sip_sdp.contains("a=rtpmap:111 opus/48000/2"));
    }

    #[test]
    fn test_parse_ice_candidate() {
        let line = "candidate:1 1 UDP 2130706431 192.168.1.100 54321 typ host";
        let candidate = parse_ice_candidate(line).unwrap();

        assert_eq!(candidate.foundation, "1");
        assert_eq!(candidate.component, 1);
        assert_eq!(candidate.protocol, "UDP");
        assert_eq!(candidate.address, "192.168.1.100");
        assert_eq!(candidate.port, 54321);
        assert_eq!(candidate.candidate_type, "host");
    }

    #[test]
    fn test_parse_media_line() {
        let line = "m=audio 10000 RTP/AVP 0 8 101";
        let info = parse_media_line(line).unwrap();

        assert_eq!(info.media_type, "audio");
        assert_eq!(info.port, 10000);
        assert_eq!(info.protocol, "RTP/AVP");
        assert_eq!(info.formats, vec!["0", "8", "101"]);
    }
}
