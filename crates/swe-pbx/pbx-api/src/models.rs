//! Consumer-facing models for PBX operations.
//!
//! These types are designed for API consumers and may wrap or
//! extend the underlying SPI types.

use pbx_spi::{AudioSource, CallId, CallInfo};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Request to make an outbound call.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallRequest {
    /// Destination (phone number, SIP URI, extension)
    pub to: String,
    /// Caller ID to present
    pub from: Option<String>,
    /// Call timeout
    pub timeout: Option<Duration>,
    /// Optional callback URL for events
    pub callback_url: Option<String>,
    /// Custom metadata
    pub metadata: Option<serde_json::Value>,
}

impl CallRequest {
    pub fn new(to: impl Into<String>) -> Self {
        Self {
            to: to.into(),
            from: None,
            timeout: None,
            callback_url: None,
            metadata: None,
        }
    }

    pub fn from(mut self, from: impl Into<String>) -> Self {
        self.from = Some(from.into());
        self
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }
}

/// Handle to an active call.
#[derive(Debug, Clone)]
pub struct CallHandle {
    /// Call identifier
    pub call_id: CallId,
    /// Provider managing this call
    pub provider: String,
    /// Call information
    pub info: CallInfo,
}

/// Summary of active calls.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallSummary {
    /// Total active calls
    pub total: usize,
    /// Inbound calls
    pub inbound: usize,
    /// Outbound calls
    pub outbound: usize,
    /// Calls on hold
    pub on_hold: usize,
}

/// IVR menu definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IvrMenu {
    /// Menu identifier
    pub id: String,
    /// Welcome/prompt message
    pub prompt: AudioSource,
    /// Menu options
    pub options: Vec<IvrOption>,
    /// Timeout before repeating prompt
    pub timeout: Duration,
    /// Maximum retry attempts
    pub max_retries: u32,
    /// What to do on invalid input
    pub invalid_action: IvrAction,
    /// What to do on timeout
    pub timeout_action: IvrAction,
    /// Allow barge-in (interrupt prompt)
    pub barge_in: bool,
}

impl Default for IvrMenu {
    fn default() -> Self {
        Self {
            id: String::new(),
            prompt: AudioSource::Silence(Duration::ZERO),
            options: Vec::new(),
            timeout: Duration::from_secs(10),
            max_retries: 3,
            invalid_action: IvrAction::Repeat,
            timeout_action: IvrAction::Repeat,
            barge_in: true,
        }
    }
}

/// Single option in an IVR menu.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IvrOption {
    /// DTMF digit(s) to select this option
    pub digits: String,
    /// Human-readable label
    pub label: String,
    /// Action to take when selected
    pub action: IvrAction,
}

/// Action to take in IVR.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IvrAction {
    /// Go to another menu
    GoToMenu(String),
    /// Transfer to destination
    Transfer(String),
    /// Play message and return
    PlayMessage(AudioSource),
    /// Collect input (e.g., account number)
    CollectInput {
        prompt: AudioSource,
        max_digits: usize,
        terminator: Option<char>,
    },
    /// Repeat current menu
    Repeat,
    /// Hang up
    Hangup,
    /// Custom callback
    Callback { url: String, data: Option<String> },
    /// Return with result
    Return(String),
}

/// Result of IVR menu navigation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IvrResult {
    /// Selected option (if any)
    pub selection: Option<IvrSelection>,
    /// Collected input (if any)
    pub collected_input: Option<String>,
    /// Final action taken
    pub action: IvrAction,
    /// Navigation path through menus
    pub path: Vec<String>,
}

/// User's menu selection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IvrSelection {
    /// Menu ID where selection was made
    pub menu_id: String,
    /// Digits pressed
    pub digits: String,
    /// Label of selected option
    pub label: String,
}

/// IVR flow definition (multi-menu).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IvrFlow {
    /// Flow identifier
    pub id: String,
    /// Entry menu ID
    pub entry_menu: String,
    /// All menus in this flow
    pub menus: Vec<IvrMenu>,
}

/// Audio prompt configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioPrompt {
    /// Primary audio source
    pub source: AudioSource,
    /// Fallback if primary fails
    pub fallback: Option<AudioSource>,
    /// Number of times to play
    pub repeat: u32,
    /// Delay between repeats
    pub repeat_delay: Duration,
}

impl AudioPrompt {
    pub fn new(source: AudioSource) -> Self {
        Self {
            source,
            fallback: None,
            repeat: 1,
            repeat_delay: Duration::from_secs(1),
        }
    }

    pub fn tts(text: impl Into<String>) -> Self {
        Self::new(AudioSource::Tts {
            text: text.into(),
            voice: None,
        })
    }

    pub fn url(url: impl Into<String>) -> Self {
        Self::new(AudioSource::Url(url.into()))
    }
}

/// Input collection configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputConfig {
    /// Maximum digits to collect
    pub max_digits: usize,
    /// Minimum digits required
    pub min_digits: usize,
    /// Terminator character
    pub terminator: Option<char>,
    /// Timeout for first digit
    pub first_digit_timeout: Duration,
    /// Timeout between digits
    pub inter_digit_timeout: Duration,
    /// Prompt to play
    pub prompt: Option<AudioPrompt>,
    /// Retry prompt on invalid input
    pub retry_prompt: Option<AudioPrompt>,
    /// Maximum retries
    pub max_retries: u32,
    /// Validation pattern (regex)
    pub pattern: Option<String>,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            max_digits: 10,
            min_digits: 1,
            terminator: Some('#'),
            first_digit_timeout: Duration::from_secs(10),
            inter_digit_timeout: Duration::from_secs(5),
            prompt: None,
            retry_prompt: None,
            max_retries: 3,
            pattern: None,
        }
    }
}
