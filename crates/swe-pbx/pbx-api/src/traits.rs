//! Service traits for PBX operations.
//!
//! Defines the consumer-facing async interfaces for call management
//! and IVR operations.

use async_trait::async_trait;

use crate::errors::{IvrResult, PbxResult};
use crate::models::{
    AudioPrompt, CallHandle, CallRequest, CallSummary, InputConfig, IvrFlow, IvrMenu,
    IvrResult as IvrFlowResult, IvrSelection,
};
use pbx_spi::{AudioSource, CallId, CallInfo, PbxEvent};
use tokio::sync::broadcast;

/// Core PBX service trait for call management.
///
/// This is the primary interface for consumers to interact with
/// the telephony system.
#[async_trait]
pub trait PbxService: Send + Sync {
    /// Make an outbound call.
    async fn make_call(&self, request: CallRequest) -> PbxResult<CallHandle>;

    /// Answer an incoming call.
    async fn answer_call(&self, call_id: &CallId) -> PbxResult<()>;

    /// Hang up a call.
    async fn hangup(&self, call_id: &CallId) -> PbxResult<()>;

    /// Place a call on hold.
    async fn hold(&self, call_id: &CallId) -> PbxResult<()>;

    /// Resume a call from hold.
    async fn resume(&self, call_id: &CallId) -> PbxResult<()>;

    /// Transfer a call to another destination.
    async fn transfer(&self, call_id: &CallId, to: &str) -> PbxResult<()>;

    /// Get information about a specific call.
    async fn get_call(&self, call_id: &CallId) -> PbxResult<CallInfo>;

    /// Get all active calls.
    async fn get_active_calls(&self) -> PbxResult<Vec<CallInfo>>;

    /// Get summary of active calls.
    async fn get_call_summary(&self) -> PbxResult<CallSummary>;

    /// Play audio on a call.
    async fn play(&self, call_id: &CallId, audio: AudioSource) -> PbxResult<String>;

    /// Stop audio playback.
    async fn stop_playback(&self, call_id: &CallId, playback_id: &str) -> PbxResult<()>;

    /// Send DTMF tones.
    async fn send_dtmf(&self, call_id: &CallId, digits: &str) -> PbxResult<()>;

    /// Collect DTMF input.
    async fn collect_digits(
        &self,
        call_id: &CallId,
        config: InputConfig,
    ) -> PbxResult<String>;

    /// Start recording a call.
    async fn start_recording(&self, call_id: &CallId) -> PbxResult<String>;

    /// Stop recording a call.
    async fn stop_recording(&self, call_id: &CallId, recording_id: &str) -> PbxResult<()>;

    /// Subscribe to PBX events.
    fn subscribe(&self) -> broadcast::Receiver<PbxEvent>;

    /// Run an IVR flow on a call.
    async fn run_ivr(&self, call_id: &CallId, flow: IvrFlow) -> PbxResult<IvrFlowResult>;
}

/// IVR-specific service trait.
///
/// Provides fine-grained control over IVR operations.
#[async_trait]
pub trait IvrService: Send + Sync {
    /// Start an IVR menu and wait for selection.
    async fn start_menu(&self, call_id: &CallId, menu: &IvrMenu) -> IvrResult<IvrSelection>;

    /// Prompt for input with validation.
    async fn prompt_input(
        &self,
        call_id: &CallId,
        prompt: &AudioPrompt,
        config: InputConfig,
    ) -> IvrResult<String>;

    /// Play a message (blocking until complete).
    async fn play_message(&self, call_id: &CallId, audio: &AudioSource) -> IvrResult<()>;

    /// Play a message with barge-in detection.
    ///
    /// Returns `Some(digit)` if user pressed a key, `None` if message played fully.
    async fn play_with_barge_in(
        &self,
        call_id: &CallId,
        audio: &AudioSource,
    ) -> IvrResult<Option<char>>;

    /// Confirm user input (yes/no).
    async fn confirm(
        &self,
        call_id: &CallId,
        prompt: &AudioPrompt,
    ) -> IvrResult<bool>;

    /// Navigate through a multi-menu IVR flow.
    async fn run_flow(&self, call_id: &CallId, flow: &IvrFlow) -> IvrResult<IvrFlowResult>;
}

/// IVR menu builder for fluent construction.
#[derive(Debug, Clone, Default)]
pub struct IvrMenuBuilder {
    menu: IvrMenu,
}

impl IvrMenuBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.menu.id = id.into();
        self
    }

    pub fn prompt(mut self, text: impl Into<String>) -> Self {
        self.menu.prompt = AudioSource::Tts {
            text: text.into(),
            voice: None,
        };
        self
    }

    pub fn prompt_audio(mut self, source: AudioSource) -> Self {
        self.menu.prompt = source;
        self
    }

    pub fn option(
        mut self,
        digit: char,
        label: impl Into<String>,
        action: crate::models::IvrAction,
    ) -> Self {
        self.menu.options.push(crate::models::IvrOption {
            digits: digit.to_string(),
            label: label.into(),
            action,
        });
        self
    }

    pub fn timeout(mut self, timeout: std::time::Duration) -> Self {
        self.menu.timeout = timeout;
        self
    }

    pub fn max_retries(mut self, retries: u32) -> Self {
        self.menu.max_retries = retries;
        self
    }

    pub fn barge_in(mut self, enabled: bool) -> Self {
        self.menu.barge_in = enabled;
        self
    }

    pub fn build(self) -> IvrMenu {
        self.menu
    }
}
