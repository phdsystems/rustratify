//! Core models for PBX operations.
//!
//! This module defines the fundamental types used across the PBX system:
//! - Identifiers (CallId, ChannelId, ExtensionId)
//! - DTMF tones and sequences
//! - Call states and directions
//! - Audio sources and prompts

use serde::{Deserialize, Serialize};
use std::fmt;
use std::time::Duration;

/// Unique identifier for a call session.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CallId(pub String);

impl CallId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CallId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Unique identifier for a channel (leg of a call).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ChannelId(pub String);

impl ChannelId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

/// Extension identifier within the PBX system.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ExtensionId(pub String);

impl ExtensionId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

/// DTMF (Dual-Tone Multi-Frequency) tones.
///
/// Standard telephone keypad tones used for IVR navigation and input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DtmfTone {
    /// Digit 0
    D0,
    /// Digit 1
    D1,
    /// Digit 2
    D2,
    /// Digit 3
    D3,
    /// Digit 4
    D4,
    /// Digit 5
    D5,
    /// Digit 6
    D6,
    /// Digit 7
    D7,
    /// Digit 8
    D8,
    /// Digit 9
    D9,
    /// Star/asterisk key (*)
    Star,
    /// Pound/hash key (#)
    Pound,
    /// Extended tone A (used in some systems)
    A,
    /// Extended tone B
    B,
    /// Extended tone C
    C,
    /// Extended tone D
    D,
}

impl DtmfTone {
    /// Convert a character to a DTMF tone.
    pub fn from_char(c: char) -> Option<Self> {
        match c {
            '0' => Some(Self::D0),
            '1' => Some(Self::D1),
            '2' => Some(Self::D2),
            '3' => Some(Self::D3),
            '4' => Some(Self::D4),
            '5' => Some(Self::D5),
            '6' => Some(Self::D6),
            '7' => Some(Self::D7),
            '8' => Some(Self::D8),
            '9' => Some(Self::D9),
            '*' => Some(Self::Star),
            '#' => Some(Self::Pound),
            'A' | 'a' => Some(Self::A),
            'B' | 'b' => Some(Self::B),
            'C' | 'c' => Some(Self::C),
            'D' | 'd' => Some(Self::D),
            _ => None,
        }
    }

    /// Convert to character representation.
    pub fn to_char(self) -> char {
        match self {
            Self::D0 => '0',
            Self::D1 => '1',
            Self::D2 => '2',
            Self::D3 => '3',
            Self::D4 => '4',
            Self::D5 => '5',
            Self::D6 => '6',
            Self::D7 => '7',
            Self::D8 => '8',
            Self::D9 => '9',
            Self::Star => '*',
            Self::Pound => '#',
            Self::A => 'A',
            Self::B => 'B',
            Self::C => 'C',
            Self::D => 'D',
        }
    }
}

impl fmt::Display for DtmfTone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_char())
    }
}

/// A sequence of DTMF tones (e.g., PIN entry).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DtmfSequence(pub Vec<DtmfTone>);

impl DtmfSequence {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn push(&mut self, tone: DtmfTone) {
        self.0.push(tone);
    }

    pub fn as_string(&self) -> String {
        self.0.iter().map(|t| t.to_char()).collect()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl From<&str> for DtmfSequence {
    fn from(s: &str) -> Self {
        Self(s.chars().filter_map(DtmfTone::from_char).collect())
    }
}

/// Current state of a call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallState {
    /// Call is being initiated
    Initiating,
    /// Call is ringing at destination
    Ringing,
    /// Call has been answered
    Answered,
    /// Call is on hold
    OnHold,
    /// Call is being transferred
    Transferring,
    /// Call has ended
    Hungup,
    /// Call failed to connect
    Failed,
}

/// Direction of a call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallDirection {
    /// Incoming call to the system
    Inbound,
    /// Outgoing call from the system
    Outbound,
    /// Internal call within the system
    Internal,
}

/// Reason for call hangup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HangupReason {
    /// Normal call completion
    Normal,
    /// Caller hung up
    CallerHangup,
    /// Callee hung up
    CalleeHangup,
    /// No answer within timeout
    NoAnswer,
    /// Destination busy
    Busy,
    /// Call rejected by destination
    Rejected,
    /// Network or system failure
    Failure(String),
    /// Transfer completed
    Transferred,
}

/// Source of audio content for playback.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AudioSource {
    /// URL to audio file (WAV, MP3)
    Url(String),
    /// Local file path
    File(String),
    /// Text to be converted to speech
    Tts { text: String, voice: Option<String> },
    /// Pre-recorded system prompt by name
    SystemPrompt(String),
    /// Silence for specified duration
    Silence(Duration),
    /// DTMF tone sequence
    Dtmf(DtmfSequence),
}

/// Configuration for DTMF input collection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DtmfInputConfig {
    /// Maximum number of digits to collect
    pub max_digits: usize,
    /// Terminator character (e.g., '#')
    pub terminator: Option<DtmfTone>,
    /// Timeout waiting for first digit
    pub first_digit_timeout: Duration,
    /// Timeout between digits
    pub inter_digit_timeout: Duration,
}

impl Default for DtmfInputConfig {
    fn default() -> Self {
        Self {
            max_digits: 10,
            terminator: Some(DtmfTone::Pound),
            first_digit_timeout: Duration::from_secs(10),
            inter_digit_timeout: Duration::from_secs(5),
        }
    }
}

/// Information about an active or completed call.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallInfo {
    /// Unique call identifier
    pub call_id: CallId,
    /// Channel identifier
    pub channel_id: Option<ChannelId>,
    /// Caller ID (from)
    pub caller_id: String,
    /// Destination (to)
    pub destination: String,
    /// Call direction
    pub direction: CallDirection,
    /// Current state
    pub state: CallState,
    /// Call start time (Unix timestamp)
    pub start_time: Option<u64>,
    /// Call answer time
    pub answer_time: Option<u64>,
    /// Call end time
    pub end_time: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dtmf_tone_conversion() {
        assert_eq!(DtmfTone::from_char('5'), Some(DtmfTone::D5));
        assert_eq!(DtmfTone::from_char('*'), Some(DtmfTone::Star));
        assert_eq!(DtmfTone::from_char('#'), Some(DtmfTone::Pound));
        assert_eq!(DtmfTone::from_char('x'), None);

        assert_eq!(DtmfTone::D5.to_char(), '5');
        assert_eq!(DtmfTone::Star.to_char(), '*');
    }

    #[test]
    fn test_dtmf_sequence() {
        let seq = DtmfSequence::from("1234#");
        assert_eq!(seq.as_string(), "1234#");
        assert_eq!(seq.len(), 5);
    }
}
