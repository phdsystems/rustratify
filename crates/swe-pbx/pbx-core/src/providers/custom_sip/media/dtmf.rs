//! DTMF handling (RFC 2833).
//!
//! Provides DTMF tone generation and detection for telephony signaling.

use pbx_spi::DtmfTone;

/// RFC 2833 telephone-event payload.
#[derive(Debug, Clone, Copy)]
pub struct DtmfEvent {
    /// Event code (0-15 for digits, 16 for flash).
    pub event: u8,
    /// End of event flag.
    pub end: bool,
    /// Volume level (0-63, where 0 is loudest).
    pub volume: u8,
    /// Duration in timestamp units.
    pub duration: u16,
}

impl DtmfEvent {
    /// Create a new DTMF event.
    pub fn new(tone: DtmfTone, duration_ms: u32, sample_rate: u32) -> Self {
        Self {
            event: tone_to_event(tone),
            end: false,
            volume: 10, // -10 dBm0
            duration: ((duration_ms * sample_rate) / 1000) as u16,
        }
    }

    /// Create end-of-event marker.
    pub fn end_event(tone: DtmfTone, total_duration_ms: u32, sample_rate: u32) -> Self {
        Self {
            event: tone_to_event(tone),
            end: true,
            volume: 10,
            duration: ((total_duration_ms * sample_rate) / 1000) as u16,
        }
    }

    /// Encode to RTP payload bytes.
    pub fn to_bytes(&self) -> [u8; 4] {
        let flags = if self.end { 0x80 } else { 0x00 } | (self.volume & 0x3F);
        [
            self.event,
            flags,
            (self.duration >> 8) as u8,
            (self.duration & 0xFF) as u8,
        ]
    }

    /// Decode from RTP payload bytes.
    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        if data.len() < 4 {
            return None;
        }
        Some(Self {
            event: data[0],
            end: (data[1] & 0x80) != 0,
            volume: data[1] & 0x3F,
            duration: ((data[2] as u16) << 8) | (data[3] as u16),
        })
    }

    /// Convert event to DtmfTone.
    pub fn to_tone(&self) -> Option<DtmfTone> {
        event_to_tone(self.event)
    }
}

/// Convert DtmfTone to RFC 2833 event code.
fn tone_to_event(tone: DtmfTone) -> u8 {
    match tone {
        DtmfTone::D0 => 0,
        DtmfTone::D1 => 1,
        DtmfTone::D2 => 2,
        DtmfTone::D3 => 3,
        DtmfTone::D4 => 4,
        DtmfTone::D5 => 5,
        DtmfTone::D6 => 6,
        DtmfTone::D7 => 7,
        DtmfTone::D8 => 8,
        DtmfTone::D9 => 9,
        DtmfTone::Star => 10,
        DtmfTone::Pound => 11,
        DtmfTone::A => 12,
        DtmfTone::B => 13,
        DtmfTone::C => 14,
        DtmfTone::D => 15,
    }
}

/// Convert RFC 2833 event code to DtmfTone.
fn event_to_tone(event: u8) -> Option<DtmfTone> {
    match event {
        0 => Some(DtmfTone::D0),
        1 => Some(DtmfTone::D1),
        2 => Some(DtmfTone::D2),
        3 => Some(DtmfTone::D3),
        4 => Some(DtmfTone::D4),
        5 => Some(DtmfTone::D5),
        6 => Some(DtmfTone::D6),
        7 => Some(DtmfTone::D7),
        8 => Some(DtmfTone::D8),
        9 => Some(DtmfTone::D9),
        10 => Some(DtmfTone::Star),
        11 => Some(DtmfTone::Pound),
        12 => Some(DtmfTone::A),
        13 => Some(DtmfTone::B),
        14 => Some(DtmfTone::C),
        15 => Some(DtmfTone::D),
        _ => None,
    }
}

/// DTMF tone frequencies for in-band generation.
pub struct DtmfFrequencies {
    pub low: f32,
    pub high: f32,
}

impl DtmfFrequencies {
    /// Get frequencies for a DTMF tone.
    pub fn for_tone(tone: DtmfTone) -> Self {
        let (low, high) = match tone {
            DtmfTone::D1 => (697.0, 1209.0),
            DtmfTone::D2 => (697.0, 1336.0),
            DtmfTone::D3 => (697.0, 1477.0),
            DtmfTone::A => (697.0, 1633.0),
            DtmfTone::D4 => (770.0, 1209.0),
            DtmfTone::D5 => (770.0, 1336.0),
            DtmfTone::D6 => (770.0, 1477.0),
            DtmfTone::B => (770.0, 1633.0),
            DtmfTone::D7 => (852.0, 1209.0),
            DtmfTone::D8 => (852.0, 1336.0),
            DtmfTone::D9 => (852.0, 1477.0),
            DtmfTone::C => (852.0, 1633.0),
            DtmfTone::Star => (941.0, 1209.0),
            DtmfTone::D0 => (941.0, 1336.0),
            DtmfTone::Pound => (941.0, 1477.0),
            DtmfTone::D => (941.0, 1633.0),
        };
        Self { low, high }
    }

    /// Generate in-band DTMF samples.
    pub fn generate_samples(&self, sample_rate: u32, duration_ms: u32, amplitude: f32) -> Vec<i16> {
        let num_samples = (sample_rate * duration_ms / 1000) as usize;
        let mut samples = Vec::with_capacity(num_samples);

        for i in 0..num_samples {
            let t = i as f32 / sample_rate as f32;
            let low = (2.0 * std::f32::consts::PI * self.low * t).sin();
            let high = (2.0 * std::f32::consts::PI * self.high * t).sin();
            let sample = ((low + high) * 0.5 * amplitude * 32767.0) as i16;
            samples.push(sample);
        }

        samples
    }
}

/// DTMF collector for aggregating received digits.
#[derive(Debug, Default)]
pub struct DtmfBuffer {
    digits: Vec<char>,
    max_digits: usize,
    terminator: Option<char>,
}

impl DtmfBuffer {
    /// Create a new buffer.
    pub fn new() -> Self {
        Self {
            digits: Vec::new(),
            max_digits: 32,
            terminator: Some('#'),
        }
    }

    /// Create with configuration.
    pub fn with_config(max_digits: usize, terminator: Option<char>) -> Self {
        Self {
            digits: Vec::new(),
            max_digits,
            terminator,
        }
    }

    /// Add a digit to the buffer.
    pub fn push(&mut self, digit: char) -> bool {
        if self.digits.len() >= self.max_digits {
            return false;
        }

        // Check for terminator
        if self.terminator == Some(digit) {
            return true; // Signal completion
        }

        self.digits.push(digit);
        self.digits.len() >= self.max_digits
    }

    /// Get collected digits.
    pub fn digits(&self) -> &[char] {
        &self.digits
    }

    /// Get digits as string.
    pub fn as_string(&self) -> String {
        self.digits.iter().collect()
    }

    /// Clear the buffer.
    pub fn clear(&mut self) {
        self.digits.clear();
    }

    /// Check if buffer is complete.
    pub fn is_complete(&self) -> bool {
        self.digits.len() >= self.max_digits
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dtmf_event_encoding() {
        let event = DtmfEvent::new(DtmfTone::D5, 100, 8000);
        let bytes = event.to_bytes();
        assert_eq!(bytes[0], 5); // Event code for '5'

        let decoded = DtmfEvent::from_bytes(&bytes).unwrap();
        assert_eq!(decoded.event, 5);
        assert!(!decoded.end);
    }

    #[test]
    fn test_dtmf_end_event() {
        let event = DtmfEvent::end_event(DtmfTone::Pound, 200, 8000);
        assert!(event.end);
        assert_eq!(event.event, 11);
    }

    #[test]
    fn test_dtmf_frequencies() {
        let freq = DtmfFrequencies::for_tone(DtmfTone::D5);
        assert_eq!(freq.low, 770.0);
        assert_eq!(freq.high, 1336.0);
    }

    #[test]
    fn test_dtmf_buffer() {
        let mut buffer = DtmfBuffer::with_config(4, Some('#'));

        assert!(!buffer.push('1'));
        assert!(!buffer.push('2'));
        assert!(!buffer.push('3'));
        assert!(buffer.push('#')); // Terminator

        assert_eq!(buffer.as_string(), "123");
    }
}
