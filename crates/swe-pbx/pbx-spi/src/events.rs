//! PBX event types for real-time call state notifications.
//!
//! Events are broadcast from providers to signal call state changes,
//! DTMF input, hangups, and other telephony events.

use crate::models::{CallId, CallState, ChannelId, DtmfTone, HangupReason};
use serde::{Deserialize, Serialize};

/// Events emitted by PBX providers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PbxEvent {
    /// New incoming call
    IncomingCall {
        call_id: CallId,
        channel_id: ChannelId,
        from: String,
        to: String,
        caller_name: Option<String>,
    },

    /// Outgoing call initiated
    OutgoingCall {
        call_id: CallId,
        channel_id: ChannelId,
        from: String,
        to: String,
    },

    /// Call is ringing at destination
    Ringing {
        call_id: CallId,
        channel_id: ChannelId,
    },

    /// Call was answered
    Answered {
        call_id: CallId,
        channel_id: ChannelId,
    },

    /// DTMF tone received
    DtmfReceived {
        call_id: CallId,
        channel_id: ChannelId,
        tone: DtmfTone,
    },

    /// Call placed on hold
    Hold {
        call_id: CallId,
        channel_id: ChannelId,
    },

    /// Call resumed from hold
    Unhold {
        call_id: CallId,
        channel_id: ChannelId,
    },

    /// Call transfer initiated
    TransferStarted {
        call_id: CallId,
        channel_id: ChannelId,
        target: String,
    },

    /// Call transfer completed
    TransferCompleted {
        call_id: CallId,
        channel_id: ChannelId,
        target: String,
    },

    /// Call ended
    Hangup {
        call_id: CallId,
        channel_id: ChannelId,
        reason: HangupReason,
        duration_secs: Option<u64>,
    },

    /// Call state changed
    StateChanged {
        call_id: CallId,
        channel_id: ChannelId,
        old_state: CallState,
        new_state: CallState,
    },

    /// Audio playback started
    PlaybackStarted {
        call_id: CallId,
        channel_id: ChannelId,
        playback_id: String,
    },

    /// Audio playback finished
    PlaybackFinished {
        call_id: CallId,
        channel_id: ChannelId,
        playback_id: String,
    },

    /// Recording started
    RecordingStarted {
        call_id: CallId,
        channel_id: ChannelId,
        recording_id: String,
    },

    /// Recording stopped
    RecordingStopped {
        call_id: CallId,
        channel_id: ChannelId,
        recording_id: String,
        duration_secs: u64,
    },

    /// Provider connection established
    Connected { provider: String },

    /// Provider connection lost
    Disconnected { provider: String, reason: String },

    /// Provider error occurred
    Error {
        provider: String,
        call_id: Option<CallId>,
        error: String,
    },
}

impl PbxEvent {
    /// Get the call ID associated with this event, if any.
    pub fn call_id(&self) -> Option<&CallId> {
        match self {
            Self::IncomingCall { call_id, .. }
            | Self::OutgoingCall { call_id, .. }
            | Self::Ringing { call_id, .. }
            | Self::Answered { call_id, .. }
            | Self::DtmfReceived { call_id, .. }
            | Self::Hold { call_id, .. }
            | Self::Unhold { call_id, .. }
            | Self::TransferStarted { call_id, .. }
            | Self::TransferCompleted { call_id, .. }
            | Self::Hangup { call_id, .. }
            | Self::StateChanged { call_id, .. }
            | Self::PlaybackStarted { call_id, .. }
            | Self::PlaybackFinished { call_id, .. }
            | Self::RecordingStarted { call_id, .. }
            | Self::RecordingStopped { call_id, .. } => Some(call_id),
            Self::Error { call_id, .. } => call_id.as_ref(),
            Self::Connected { .. } | Self::Disconnected { .. } => None,
        }
    }

    /// Get the channel ID associated with this event, if any.
    pub fn channel_id(&self) -> Option<&ChannelId> {
        match self {
            Self::IncomingCall { channel_id, .. }
            | Self::OutgoingCall { channel_id, .. }
            | Self::Ringing { channel_id, .. }
            | Self::Answered { channel_id, .. }
            | Self::DtmfReceived { channel_id, .. }
            | Self::Hold { channel_id, .. }
            | Self::Unhold { channel_id, .. }
            | Self::TransferStarted { channel_id, .. }
            | Self::TransferCompleted { channel_id, .. }
            | Self::Hangup { channel_id, .. }
            | Self::StateChanged { channel_id, .. }
            | Self::PlaybackStarted { channel_id, .. }
            | Self::PlaybackFinished { channel_id, .. }
            | Self::RecordingStarted { channel_id, .. }
            | Self::RecordingStopped { channel_id, .. } => Some(channel_id),
            Self::Connected { .. } | Self::Disconnected { .. } | Self::Error { .. } => None,
        }
    }

    /// Check if this is a call-related event.
    pub fn is_call_event(&self) -> bool {
        self.call_id().is_some()
    }

    /// Check if this is a connection-related event.
    pub fn is_connection_event(&self) -> bool {
        matches!(self, Self::Connected { .. } | Self::Disconnected { .. })
    }

    /// Check if this is an error event.
    pub fn is_error(&self) -> bool {
        matches!(self, Self::Error { .. })
    }
}

/// Metadata about a call event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventMetadata {
    /// Event timestamp (Unix milliseconds)
    pub timestamp_ms: u64,
    /// Provider that generated the event
    pub provider: String,
    /// Sequence number for ordering
    pub sequence: u64,
}

/// Wrapper combining event with metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimestampedEvent {
    /// The event
    pub event: PbxEvent,
    /// Event metadata
    pub metadata: EventMetadata,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_call_id() {
        let event = PbxEvent::IncomingCall {
            call_id: CallId::new("test-123"),
            channel_id: ChannelId::new("chan-1"),
            from: "+15551234567".to_string(),
            to: "+15559876543".to_string(),
            caller_name: Some("Test Caller".to_string()),
        };

        assert_eq!(event.call_id().map(|c| c.as_str()), Some("test-123"));
        assert!(event.is_call_event());
        assert!(!event.is_connection_event());
    }

    #[test]
    fn test_connection_event() {
        let event = PbxEvent::Connected {
            provider: "asterisk".to_string(),
        };

        assert!(event.call_id().is_none());
        assert!(!event.is_call_event());
        assert!(event.is_connection_event());
    }
}
