//! ICE (Interactive Connectivity Establishment) support.
//!
//! Handles STUN/TURN for NAT traversal.

use super::IceCandidate;
use super::super::config::WebRtcConfig;
use pbx_spi::{ProviderError, ProviderResult};
use std::net::SocketAddr;

/// Gather ICE candidates using configured STUN/TURN servers.
pub async fn gather_candidates(config: &WebRtcConfig) -> ProviderResult<Vec<IceCandidate>> {
    let mut candidates = Vec::new();

    // Add host candidates (local addresses)
    if let Ok(local_addrs) = get_local_addresses() {
        for (i, addr) in local_addrs.into_iter().enumerate() {
            candidates.push(IceCandidate {
                foundation: format!("host{}", i),
                component: 1,
                protocol: "UDP".to_string(),
                priority: calculate_priority("host", i as u32),
                address: addr.ip().to_string(),
                port: 0, // Will be assigned
                candidate_type: "host".to_string(),
                related_address: None,
                related_port: None,
            });
        }
    }

    // Gather server reflexive candidates via STUN
    for (i, stun_url) in config.stun_servers.iter().enumerate() {
        if let Ok(srflx) = gather_stun_candidate(stun_url).await {
            let mut candidate = srflx;
            candidate.foundation = format!("srflx{}", i);
            candidate.priority = calculate_priority("srflx", i as u32);
            candidates.push(candidate);
        }
    }

    // Gather relay candidates via TURN
    for (i, turn) in config.turn_servers.iter().enumerate() {
        if let Ok(relay) = gather_turn_candidate(&turn.url, &turn.username, &turn.credential).await {
            let mut candidate = relay;
            candidate.foundation = format!("relay{}", i);
            candidate.priority = calculate_priority("relay", i as u32);
            candidates.push(candidate);
        }
    }

    Ok(candidates)
}

/// Get local network addresses.
fn get_local_addresses() -> ProviderResult<Vec<SocketAddr>> {
    // Simplified - in production, enumerate all interfaces
    Ok(vec![
        "0.0.0.0:0".parse().unwrap(),
    ])
}

/// Gather server-reflexive candidate via STUN.
async fn gather_stun_candidate(stun_url: &str) -> ProviderResult<IceCandidate> {
    // Parse STUN URL (stun:host:port)
    let _url = stun_url.strip_prefix("stun:").ok_or_else(|| {
        ProviderError::Configuration(format!("Invalid STUN URL: {}", stun_url))
    })?;

    // TODO: Implement actual STUN binding request
    // For now, return a placeholder

    tracing::debug!(stun_url = %stun_url, "Gathering STUN candidate");

    Ok(IceCandidate {
        foundation: "srflx".to_string(),
        component: 1,
        protocol: "UDP".to_string(),
        priority: 0,
        address: "0.0.0.0".to_string(),
        port: 0,
        candidate_type: "srflx".to_string(),
        related_address: Some("0.0.0.0".to_string()),
        related_port: Some(0),
    })
}

/// Gather relay candidate via TURN.
async fn gather_turn_candidate(
    turn_url: &str,
    _username: &str,
    _credential: &str,
) -> ProviderResult<IceCandidate> {
    // Parse TURN URL
    let _url = turn_url.strip_prefix("turn:").or_else(|| turn_url.strip_prefix("turns:")).ok_or_else(|| {
        ProviderError::Configuration(format!("Invalid TURN URL: {}", turn_url))
    })?;

    // TODO: Implement actual TURN allocation

    tracing::debug!(turn_url = %turn_url, "Gathering TURN candidate");

    Ok(IceCandidate {
        foundation: "relay".to_string(),
        component: 1,
        protocol: "UDP".to_string(),
        priority: 0,
        address: "0.0.0.0".to_string(),
        port: 0,
        candidate_type: "relay".to_string(),
        related_address: Some("0.0.0.0".to_string()),
        related_port: Some(0),
    })
}

/// Calculate ICE candidate priority.
/// Formula: priority = (2^24)*(type preference) + (2^8)*(local preference) + (256 - component ID)
fn calculate_priority(candidate_type: &str, local_pref: u32) -> u32 {
    let type_pref = match candidate_type {
        "host" => 126,
        "prflx" => 110,
        "srflx" => 100,
        "relay" => 0,
        _ => 0,
    };

    (type_pref << 24) + ((local_pref & 0xFFFF) << 8) + 255
}

/// STUN message types.
#[derive(Debug, Clone, Copy)]
pub enum StunMessageType {
    BindingRequest = 0x0001,
    BindingResponse = 0x0101,
    BindingErrorResponse = 0x0111,
}

/// STUN attribute types.
#[derive(Debug, Clone, Copy)]
pub enum StunAttributeType {
    MappedAddress = 0x0001,
    XorMappedAddress = 0x0020,
    Username = 0x0006,
    MessageIntegrity = 0x0008,
    Fingerprint = 0x8028,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_priority_calculation() {
        let host_prio = calculate_priority("host", 0);
        let srflx_prio = calculate_priority("srflx", 0);
        let relay_prio = calculate_priority("relay", 0);

        assert!(host_prio > srflx_prio);
        assert!(srflx_prio > relay_prio);
    }

    #[test]
    fn test_ice_candidate_to_sdp() {
        let candidate = IceCandidate {
            foundation: "1".to_string(),
            component: 1,
            protocol: "UDP".to_string(),
            priority: 2130706431,
            address: "192.168.1.100".to_string(),
            port: 54321,
            candidate_type: "host".to_string(),
            related_address: None,
            related_port: None,
        };

        let sdp = candidate.to_sdp_attribute();
        assert!(sdp.contains("candidate:1"));
        assert!(sdp.contains("192.168.1.100"));
        assert!(sdp.contains("typ host"));
    }
}
