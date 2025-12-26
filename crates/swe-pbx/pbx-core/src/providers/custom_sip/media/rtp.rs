//! RTP packet handling.
//!
//! Provides RTP packet encoding/decoding per RFC 3550.

/// RTP packet header.
#[derive(Debug, Clone)]
pub struct RtpHeader {
    /// RTP version (always 2).
    pub version: u8,
    /// Padding flag.
    pub padding: bool,
    /// Extension flag.
    pub extension: bool,
    /// CSRC count.
    pub csrc_count: u8,
    /// Marker bit.
    pub marker: bool,
    /// Payload type.
    pub payload_type: u8,
    /// Sequence number.
    pub sequence: u16,
    /// Timestamp.
    pub timestamp: u32,
    /// Synchronization source.
    pub ssrc: u32,
    /// Contributing sources.
    pub csrc: Vec<u32>,
}

impl RtpHeader {
    /// Minimum header size in bytes.
    pub const MIN_SIZE: usize = 12;

    /// Create a new RTP header.
    pub fn new(payload_type: u8, sequence: u16, timestamp: u32, ssrc: u32) -> Self {
        Self {
            version: 2,
            padding: false,
            extension: false,
            csrc_count: 0,
            marker: false,
            payload_type,
            sequence,
            timestamp,
            ssrc,
            csrc: Vec::new(),
        }
    }

    /// Set the marker bit.
    pub fn with_marker(mut self, marker: bool) -> Self {
        self.marker = marker;
        self
    }

    /// Encode header to bytes.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::MIN_SIZE + self.csrc.len() * 4);

        // First byte: V=2, P, X, CC
        let byte0 = (self.version << 6)
            | if self.padding { 0x20 } else { 0 }
            | if self.extension { 0x10 } else { 0 }
            | (self.csrc_count & 0x0F);
        bytes.push(byte0);

        // Second byte: M, PT
        let byte1 = if self.marker { 0x80 } else { 0 } | (self.payload_type & 0x7F);
        bytes.push(byte1);

        // Sequence number (big-endian)
        bytes.push((self.sequence >> 8) as u8);
        bytes.push((self.sequence & 0xFF) as u8);

        // Timestamp (big-endian)
        bytes.push((self.timestamp >> 24) as u8);
        bytes.push((self.timestamp >> 16) as u8);
        bytes.push((self.timestamp >> 8) as u8);
        bytes.push((self.timestamp & 0xFF) as u8);

        // SSRC (big-endian)
        bytes.push((self.ssrc >> 24) as u8);
        bytes.push((self.ssrc >> 16) as u8);
        bytes.push((self.ssrc >> 8) as u8);
        bytes.push((self.ssrc & 0xFF) as u8);

        // CSRC list
        for csrc in &self.csrc {
            bytes.push((csrc >> 24) as u8);
            bytes.push((csrc >> 16) as u8);
            bytes.push((csrc >> 8) as u8);
            bytes.push((csrc & 0xFF) as u8);
        }

        bytes
    }

    /// Decode header from bytes.
    pub fn from_bytes(data: &[u8]) -> Option<(Self, usize)> {
        if data.len() < Self::MIN_SIZE {
            return None;
        }

        let version = (data[0] >> 6) & 0x03;
        if version != 2 {
            return None;
        }

        let padding = (data[0] & 0x20) != 0;
        let extension = (data[0] & 0x10) != 0;
        let csrc_count = data[0] & 0x0F;
        let marker = (data[1] & 0x80) != 0;
        let payload_type = data[1] & 0x7F;

        let sequence = ((data[2] as u16) << 8) | (data[3] as u16);
        let timestamp = ((data[4] as u32) << 24)
            | ((data[5] as u32) << 16)
            | ((data[6] as u32) << 8)
            | (data[7] as u32);
        let ssrc = ((data[8] as u32) << 24)
            | ((data[9] as u32) << 16)
            | ((data[10] as u32) << 8)
            | (data[11] as u32);

        let header_size = Self::MIN_SIZE + (csrc_count as usize) * 4;
        if data.len() < header_size {
            return None;
        }

        let mut csrc = Vec::with_capacity(csrc_count as usize);
        for i in 0..csrc_count as usize {
            let offset = Self::MIN_SIZE + i * 4;
            let c = ((data[offset] as u32) << 24)
                | ((data[offset + 1] as u32) << 16)
                | ((data[offset + 2] as u32) << 8)
                | (data[offset + 3] as u32);
            csrc.push(c);
        }

        Some((
            Self {
                version,
                padding,
                extension,
                csrc_count,
                marker,
                payload_type,
                sequence,
                timestamp,
                ssrc,
                csrc,
            },
            header_size,
        ))
    }
}

/// Complete RTP packet.
#[derive(Debug, Clone)]
pub struct RtpPacket {
    /// Packet header.
    pub header: RtpHeader,
    /// Payload data.
    pub payload: Vec<u8>,
}

impl RtpPacket {
    /// Create a new RTP packet.
    pub fn new(header: RtpHeader, payload: Vec<u8>) -> Self {
        Self { header, payload }
    }

    /// Encode packet to bytes.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = self.header.to_bytes();
        bytes.extend_from_slice(&self.payload);
        bytes
    }

    /// Decode packet from bytes.
    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        let (header, header_size) = RtpHeader::from_bytes(data)?;
        let payload = data[header_size..].to_vec();
        Some(Self { header, payload })
    }
}

/// RTCP packet types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RtcpPacketType {
    SenderReport = 200,
    ReceiverReport = 201,
    SourceDescription = 202,
    Goodbye = 203,
    ApplicationDefined = 204,
}

/// Basic RTCP sender report.
#[derive(Debug, Clone)]
pub struct RtcpSenderReport {
    pub ssrc: u32,
    pub ntp_timestamp: u64,
    pub rtp_timestamp: u32,
    pub sender_packet_count: u32,
    pub sender_octet_count: u32,
}

impl RtcpSenderReport {
    /// Encode to bytes.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(28);

        // Header: V=2, P=0, RC=0, PT=200, length=6
        bytes.push(0x80);
        bytes.push(200);
        bytes.push(0);
        bytes.push(6);

        // SSRC
        bytes.extend_from_slice(&self.ssrc.to_be_bytes());

        // NTP timestamp
        bytes.extend_from_slice(&self.ntp_timestamp.to_be_bytes());

        // RTP timestamp
        bytes.extend_from_slice(&self.rtp_timestamp.to_be_bytes());

        // Sender packet count
        bytes.extend_from_slice(&self.sender_packet_count.to_be_bytes());

        // Sender octet count
        bytes.extend_from_slice(&self.sender_octet_count.to_be_bytes());

        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rtp_header_encoding() {
        let header = RtpHeader::new(0, 1234, 5678, 0xDEADBEEF);
        let bytes = header.to_bytes();

        assert_eq!(bytes.len(), RtpHeader::MIN_SIZE);
        assert_eq!(bytes[0] & 0xC0, 0x80); // Version 2
        assert_eq!(bytes[1] & 0x7F, 0); // Payload type 0
    }

    #[test]
    fn test_rtp_header_roundtrip() {
        let header = RtpHeader::new(8, 1000, 160000, 0x12345678).with_marker(true);
        let bytes = header.to_bytes();
        let (decoded, size) = RtpHeader::from_bytes(&bytes).unwrap();

        assert_eq!(size, RtpHeader::MIN_SIZE);
        assert_eq!(decoded.payload_type, 8);
        assert_eq!(decoded.sequence, 1000);
        assert_eq!(decoded.timestamp, 160000);
        assert_eq!(decoded.ssrc, 0x12345678);
        assert!(decoded.marker);
    }

    #[test]
    fn test_rtp_packet_roundtrip() {
        let header = RtpHeader::new(0, 100, 1600, 0xABCD);
        let payload = vec![0x80; 160]; // 20ms of u-law silence
        let packet = RtpPacket::new(header, payload.clone());

        let bytes = packet.to_bytes();
        let decoded = RtpPacket::from_bytes(&bytes).unwrap();

        assert_eq!(decoded.header.sequence, 100);
        assert_eq!(decoded.payload, payload);
    }
}
