//! SIP dialog state machine.
//!
//! Implements RFC 3261 dialog state handling.

use super::super::backend::{DialogHandle, DialogState};
use std::collections::HashMap;
use tokio::sync::RwLock;

/// Dialog manager for tracking all active dialogs.
pub struct DialogManager {
    dialogs: RwLock<HashMap<String, DialogInfo>>,
}

impl DialogManager {
    /// Create a new dialog manager.
    pub fn new() -> Self {
        Self {
            dialogs: RwLock::new(HashMap::new()),
        }
    }

    /// Add a new dialog.
    pub async fn add(&self, handle: DialogHandle, info: DialogInfo) {
        let mut dialogs = self.dialogs.write().await;
        dialogs.insert(handle.id().to_string(), info);
    }

    /// Get dialog info.
    pub async fn get(&self, handle: &DialogHandle) -> Option<DialogInfo> {
        let dialogs = self.dialogs.read().await;
        dialogs.get(handle.id()).cloned()
    }

    /// Update dialog state.
    pub async fn update_state(&self, handle: &DialogHandle, state: DialogState) {
        let mut dialogs = self.dialogs.write().await;
        if let Some(info) = dialogs.get_mut(handle.id()) {
            info.state = state;
        }
    }

    /// Remove dialog.
    pub async fn remove(&self, handle: &DialogHandle) -> Option<DialogInfo> {
        let mut dialogs = self.dialogs.write().await;
        dialogs.remove(handle.id())
    }

    /// Get all active dialogs.
    pub async fn active_dialogs(&self) -> Vec<DialogHandle> {
        let dialogs = self.dialogs.read().await;
        dialogs
            .iter()
            .filter(|(_, info)| !matches!(info.state, DialogState::Terminated | DialogState::Failed))
            .map(|(_, info)| info.handle.clone())
            .collect()
    }

    /// Count active dialogs.
    pub async fn active_count(&self) -> usize {
        let dialogs = self.dialogs.read().await;
        dialogs
            .values()
            .filter(|info| !matches!(info.state, DialogState::Terminated | DialogState::Failed))
            .count()
    }
}

impl Default for DialogManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Information about a SIP dialog.
#[derive(Debug, Clone)]
pub struct DialogInfo {
    /// Dialog handle.
    pub handle: DialogHandle,
    /// Current state.
    pub state: DialogState,
    /// Local URI (From/To depending on role).
    pub local_uri: String,
    /// Remote URI.
    pub remote_uri: String,
    /// Local CSeq.
    pub local_cseq: u32,
    /// Remote CSeq.
    pub remote_cseq: Option<u32>,
    /// Route set.
    pub route_set: Vec<String>,
    /// Secure flag (SIPS).
    pub secure: bool,
    /// Creation timestamp.
    pub created_at: u64,
}

impl DialogInfo {
    /// Create new dialog info.
    pub fn new(
        handle: DialogHandle,
        local_uri: impl Into<String>,
        remote_uri: impl Into<String>,
    ) -> Self {
        Self {
            handle,
            state: DialogState::Calling,
            local_uri: local_uri.into(),
            remote_uri: remote_uri.into(),
            local_cseq: 1,
            remote_cseq: None,
            route_set: Vec::new(),
            secure: false,
            created_at: super::unix_timestamp(),
        }
    }

    /// Increment and get next CSeq.
    pub fn next_cseq(&mut self) -> u32 {
        self.local_cseq += 1;
        self.local_cseq
    }

    /// Check if dialog is in early state.
    pub fn is_early(&self) -> bool {
        matches!(self.state, DialogState::Calling | DialogState::Proceeding)
    }

    /// Check if dialog is confirmed.
    pub fn is_confirmed(&self) -> bool {
        matches!(self.state, DialogState::Confirmed)
    }

    /// Check if dialog is terminated.
    pub fn is_terminated(&self) -> bool {
        matches!(self.state, DialogState::Terminated | DialogState::Failed)
    }
}

/// Dialog state transition validator.
pub fn is_valid_transition(from: DialogState, to: DialogState) -> bool {
    match (from, to) {
        // Initial state transitions
        (DialogState::Calling, DialogState::Proceeding) => true,
        (DialogState::Calling, DialogState::Confirmed) => true,
        (DialogState::Calling, DialogState::Terminated) => true,
        (DialogState::Calling, DialogState::Failed) => true,

        // Proceeding transitions
        (DialogState::Proceeding, DialogState::Confirmed) => true,
        (DialogState::Proceeding, DialogState::Terminated) => true,
        (DialogState::Proceeding, DialogState::Failed) => true,

        // Confirmed transitions
        (DialogState::Confirmed, DialogState::Terminated) => true,
        (DialogState::Confirmed, DialogState::Failed) => true,

        // No transitions from terminal states
        (DialogState::Terminated, _) => false,
        (DialogState::Failed, _) => false,

        // Same state is valid (no change)
        (a, b) if a == b => true,

        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_dialog_manager() {
        let manager = DialogManager::new();
        let handle = DialogHandle::new("call-1", "tag-1");

        let info = DialogInfo::new(
            handle.clone(),
            "sip:alice@example.com",
            "sip:bob@example.com",
        );

        manager.add(handle.clone(), info).await;

        let retrieved = manager.get(&handle).await.unwrap();
        assert_eq!(retrieved.local_uri, "sip:alice@example.com");

        manager.update_state(&handle, DialogState::Confirmed).await;
        let updated = manager.get(&handle).await.unwrap();
        assert!(updated.is_confirmed());

        assert_eq!(manager.active_count().await, 1);

        manager.remove(&handle).await;
        assert!(manager.get(&handle).await.is_none());
    }

    #[test]
    fn test_dialog_info() {
        let handle = DialogHandle::new("call-2", "tag-2");
        let mut info = DialogInfo::new(handle, "sip:a@b.com", "sip:c@d.com");

        assert!(info.is_early());
        assert!(!info.is_confirmed());

        info.state = DialogState::Confirmed;
        assert!(info.is_confirmed());

        let cseq = info.next_cseq();
        assert_eq!(cseq, 2);
    }

    #[test]
    fn test_state_transitions() {
        // Valid transitions
        assert!(is_valid_transition(DialogState::Calling, DialogState::Proceeding));
        assert!(is_valid_transition(DialogState::Calling, DialogState::Confirmed));
        assert!(is_valid_transition(DialogState::Proceeding, DialogState::Confirmed));
        assert!(is_valid_transition(DialogState::Confirmed, DialogState::Terminated));

        // Invalid transitions
        assert!(!is_valid_transition(DialogState::Terminated, DialogState::Confirmed));
        assert!(!is_valid_transition(DialogState::Proceeding, DialogState::Calling));
    }
}
