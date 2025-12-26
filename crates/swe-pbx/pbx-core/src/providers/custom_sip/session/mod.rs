//! Session management for SIP calls.
//!
//! Handles call state machine and dialog tracking.

pub mod dialog;

use super::backend::{DialogHandle, DialogState, SessionDescription};
use super::media::RtpSession;
use pbx_spi::{CallDirection, CallId, CallInfo, CallState, ChannelId};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// Active call session with all associated state.
#[derive(Debug)]
pub struct CallSession {
    /// Call information.
    pub info: CallInfo,
    /// SIP dialog handle.
    pub dialog: DialogHandle,
    /// RTP media session.
    pub rtp_session: Option<Arc<RtpSession>>,
    /// Active recording ID.
    pub recording_id: Option<String>,
    /// DTMF buffer for collected digits.
    pub dtmf_buffer: Vec<char>,
    /// Local SDP.
    pub local_sdp: Option<SessionDescription>,
    /// Remote SDP.
    pub remote_sdp: Option<SessionDescription>,
}

impl CallSession {
    /// Create a new outbound call session.
    pub fn new_outbound(
        call_id: CallId,
        channel_id: ChannelId,
        from: &str,
        to: &str,
        dialog: DialogHandle,
    ) -> Self {
        Self {
            info: CallInfo {
                call_id,
                channel_id: Some(channel_id),
                caller_id: from.to_string(),
                destination: to.to_string(),
                direction: CallDirection::Outbound,
                state: CallState::Initiating,
                start_time: Some(unix_timestamp()),
                answer_time: None,
                end_time: None,
            },
            dialog,
            rtp_session: None,
            recording_id: None,
            dtmf_buffer: Vec::new(),
            local_sdp: None,
            remote_sdp: None,
        }
    }

    /// Create a new inbound call session.
    pub fn new_inbound(
        call_id: CallId,
        channel_id: ChannelId,
        from: &str,
        to: &str,
        dialog: DialogHandle,
        remote_sdp: SessionDescription,
    ) -> Self {
        Self {
            info: CallInfo {
                call_id,
                channel_id: Some(channel_id),
                caller_id: from.to_string(),
                destination: to.to_string(),
                direction: CallDirection::Inbound,
                state: CallState::Ringing,
                start_time: Some(unix_timestamp()),
                answer_time: None,
                end_time: None,
            },
            dialog,
            rtp_session: None,
            recording_id: None,
            dtmf_buffer: Vec::new(),
            local_sdp: None,
            remote_sdp: Some(remote_sdp),
        }
    }

    /// Update call state.
    pub fn set_state(&mut self, state: CallState) {
        let old_state = self.info.state;
        self.info.state = state;

        match state {
            CallState::Answered => {
                if self.info.answer_time.is_none() {
                    self.info.answer_time = Some(unix_timestamp());
                }
            }
            CallState::Hungup | CallState::Failed => {
                self.info.end_time = Some(unix_timestamp());
            }
            _ => {}
        }

        tracing::debug!(
            call_id = %self.info.call_id.as_str(),
            old_state = ?old_state,
            new_state = ?state,
            "Call state changed"
        );
    }

    /// Get call duration in seconds.
    pub fn duration_secs(&self) -> Option<u64> {
        self.info.answer_time.map(|answer| {
            let end = self.info.end_time.unwrap_or_else(unix_timestamp);
            end.saturating_sub(answer)
        })
    }

    /// Check if call is active (not terminated).
    pub fn is_active(&self) -> bool {
        !matches!(
            self.info.state,
            CallState::Hungup | CallState::Failed
        )
    }

    /// Set RTP session.
    pub fn set_rtp_session(&mut self, session: Arc<RtpSession>) {
        self.rtp_session = Some(session);
    }

    /// Add DTMF digit to buffer.
    pub fn add_dtmf(&mut self, digit: char) {
        self.dtmf_buffer.push(digit);
    }

    /// Get and clear DTMF buffer.
    pub fn take_dtmf(&mut self) -> Vec<char> {
        std::mem::take(&mut self.dtmf_buffer)
    }
}

/// Map SIP dialog state to PBX call state.
pub fn dialog_state_to_call_state(dialog_state: DialogState) -> CallState {
    match dialog_state {
        DialogState::Calling => CallState::Initiating,
        DialogState::Proceeding => CallState::Ringing,
        DialogState::Confirmed => CallState::Answered,
        DialogState::Terminated => CallState::Hungup,
        DialogState::Failed => CallState::Failed,
    }
}

/// Get current Unix timestamp.
pub fn unix_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_outbound_session_creation() {
        let dialog = DialogHandle::new("call-1", "tag-1");
        let session = CallSession::new_outbound(
            CallId::new("call-1"),
            ChannelId::new("chan-1"),
            "+15551234567",
            "+15559876543",
            dialog,
        );

        assert_eq!(session.info.direction, CallDirection::Outbound);
        assert_eq!(session.info.state, CallState::Initiating);
        assert!(session.info.start_time.is_some());
        assert!(session.info.answer_time.is_none());
    }

    #[test]
    fn test_inbound_session_creation() {
        let dialog = DialogHandle::new("call-2", "tag-2");
        let sdp = SessionDescription::default();
        let session = CallSession::new_inbound(
            CallId::new("call-2"),
            ChannelId::new("chan-2"),
            "+15551111111",
            "+15552222222",
            dialog,
            sdp,
        );

        assert_eq!(session.info.direction, CallDirection::Inbound);
        assert_eq!(session.info.state, CallState::Ringing);
    }

    #[test]
    fn test_state_transitions() {
        let dialog = DialogHandle::new("call-3", "tag-3");
        let mut session = CallSession::new_outbound(
            CallId::new("call-3"),
            ChannelId::new("chan-3"),
            "+1555",
            "+1666",
            dialog,
        );

        session.set_state(CallState::Ringing);
        assert_eq!(session.info.state, CallState::Ringing);
        assert!(session.info.answer_time.is_none());

        session.set_state(CallState::Answered);
        assert_eq!(session.info.state, CallState::Answered);
        assert!(session.info.answer_time.is_some());

        session.set_state(CallState::Hungup);
        assert!(!session.is_active());
        assert!(session.info.end_time.is_some());
    }

    #[test]
    fn test_dtmf_buffer() {
        let dialog = DialogHandle::new("call-4", "tag-4");
        let mut session = CallSession::new_outbound(
            CallId::new("call-4"),
            ChannelId::new("chan-4"),
            "+1",
            "+2",
            dialog,
        );

        session.add_dtmf('1');
        session.add_dtmf('2');
        session.add_dtmf('3');

        let digits = session.take_dtmf();
        assert_eq!(digits, vec!['1', '2', '3']);
        assert!(session.dtmf_buffer.is_empty());
    }

    #[test]
    fn test_dialog_state_mapping() {
        assert_eq!(
            dialog_state_to_call_state(DialogState::Calling),
            CallState::Initiating
        );
        assert_eq!(
            dialog_state_to_call_state(DialogState::Proceeding),
            CallState::Ringing
        );
        assert_eq!(
            dialog_state_to_call_state(DialogState::Confirmed),
            CallState::Answered
        );
    }
}
