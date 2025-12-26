//! Configuration types for PBX providers.
//!
//! Defines configuration structures for different PBX backends:
//! - Asterisk (AMI/ARI)
//! - Twilio
//! - Custom SIP

use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Common provider configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    /// Provider name/identifier
    pub name: String,
    /// Whether this provider is enabled
    pub enabled: bool,
    /// Connection timeout
    #[serde(with = "humantime_serde", default = "default_timeout")]
    pub timeout: Duration,
    /// Maximum retry attempts
    #[serde(default = "default_retries")]
    pub max_retries: u32,
    /// Retry delay
    #[serde(with = "humantime_serde", default = "default_retry_delay")]
    pub retry_delay: Duration,
}

fn default_timeout() -> Duration {
    Duration::from_secs(30)
}

fn default_retries() -> u32 {
    3
}

fn default_retry_delay() -> Duration {
    Duration::from_secs(1)
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            name: "default".to_string(),
            enabled: true,
            timeout: default_timeout(),
            max_retries: default_retries(),
            retry_delay: default_retry_delay(),
        }
    }
}

/// Asterisk Manager Interface (AMI) configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AsteriskAmiConfig {
    /// AMI host address
    pub host: String,
    /// AMI port (default: 5038)
    #[serde(default = "default_ami_port")]
    pub port: u16,
    /// AMI username
    pub username: String,
    /// AMI secret/password
    pub secret: String,
    /// Enable TLS
    #[serde(default)]
    pub tls: bool,
}

fn default_ami_port() -> u16 {
    5038
}

impl Default for AsteriskAmiConfig {
    fn default() -> Self {
        Self {
            host: "localhost".to_string(),
            port: default_ami_port(),
            username: "admin".to_string(),
            secret: String::new(),
            tls: false,
        }
    }
}

/// Asterisk REST Interface (ARI) configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AsteriskAriConfig {
    /// ARI base URL (e.g., http://localhost:8088/ari)
    pub base_url: String,
    /// ARI username
    pub username: String,
    /// ARI password
    pub password: String,
    /// Application name for ARI events
    pub app_name: String,
}

impl Default for AsteriskAriConfig {
    fn default() -> Self {
        Self {
            base_url: "http://localhost:8088/ari".to_string(),
            username: "asterisk".to_string(),
            password: String::new(),
            app_name: "swe-pbx".to_string(),
        }
    }
}

/// Combined Asterisk configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AsteriskConfig {
    /// Common provider config
    #[serde(flatten)]
    pub provider: ProviderConfig,
    /// AMI configuration (for call control)
    pub ami: Option<AsteriskAmiConfig>,
    /// ARI configuration (for advanced features)
    pub ari: Option<AsteriskAriConfig>,
    /// Default context for originating calls
    #[serde(default = "default_context")]
    pub default_context: String,
}

fn default_context() -> String {
    "default".to_string()
}

impl Default for AsteriskConfig {
    fn default() -> Self {
        Self {
            provider: ProviderConfig {
                name: "asterisk".to_string(),
                ..Default::default()
            },
            ami: Some(AsteriskAmiConfig::default()),
            ari: None,
            default_context: default_context(),
        }
    }
}

/// Twilio API configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TwilioConfig {
    /// Common provider config
    #[serde(flatten)]
    pub provider: ProviderConfig,
    /// Twilio Account SID
    pub account_sid: String,
    /// Twilio Auth Token
    pub auth_token: String,
    /// Default from phone number (E.164 format)
    pub default_from: String,
    /// Webhook base URL for TwiML callbacks
    pub webhook_base_url: Option<String>,
    /// API base URL (for testing/proxy)
    #[serde(default = "default_twilio_api_url")]
    pub api_base_url: String,
}

fn default_twilio_api_url() -> String {
    "https://api.twilio.com".to_string()
}

impl Default for TwilioConfig {
    fn default() -> Self {
        Self {
            provider: ProviderConfig {
                name: "twilio".to_string(),
                ..Default::default()
            },
            account_sid: String::new(),
            auth_token: String::new(),
            default_from: String::new(),
            webhook_base_url: None,
            api_base_url: default_twilio_api_url(),
        }
    }
}

impl TwilioConfig {
    /// Create config from environment variables.
    ///
    /// Expected variables:
    /// - TWILIO_ACCOUNT_SID
    /// - TWILIO_AUTH_TOKEN
    /// - TWILIO_FROM_NUMBER
    /// - TWILIO_WEBHOOK_URL (optional)
    pub fn from_env() -> Result<Self, std::env::VarError> {
        Ok(Self {
            provider: ProviderConfig {
                name: "twilio".to_string(),
                ..Default::default()
            },
            account_sid: std::env::var("TWILIO_ACCOUNT_SID")?,
            auth_token: std::env::var("TWILIO_AUTH_TOKEN")?,
            default_from: std::env::var("TWILIO_FROM_NUMBER")?,
            webhook_base_url: std::env::var("TWILIO_WEBHOOK_URL").ok(),
            api_base_url: std::env::var("TWILIO_API_URL")
                .unwrap_or_else(|_| default_twilio_api_url()),
        })
    }
}

/// Custom SIP provider configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomSipConfig {
    /// Common provider config
    #[serde(flatten)]
    pub provider: ProviderConfig,
    /// SIP server host
    pub sip_host: String,
    /// SIP port
    #[serde(default = "default_sip_port")]
    pub sip_port: u16,
    /// SIP transport (UDP/TCP/TLS)
    #[serde(default)]
    pub transport: SipTransport,
    /// SIP username
    pub username: Option<String>,
    /// SIP password
    pub password: Option<String>,
    /// SIP realm for authentication
    pub realm: Option<String>,
    /// Enable SRTP for media encryption
    #[serde(default)]
    pub srtp: bool,
}

fn default_sip_port() -> u16 {
    5060
}

/// SIP transport protocol.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SipTransport {
    #[default]
    Udp,
    Tcp,
    Tls,
    Ws,
    Wss,
}

impl Default for CustomSipConfig {
    fn default() -> Self {
        Self {
            provider: ProviderConfig {
                name: "custom-sip".to_string(),
                ..Default::default()
            },
            sip_host: "localhost".to_string(),
            sip_port: default_sip_port(),
            transport: SipTransport::default(),
            username: None,
            password: None,
            realm: None,
            srtp: false,
        }
    }
}

/// IVR configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IvrConfig {
    /// Default timeout for menu selections
    #[serde(with = "humantime_serde", default = "default_ivr_timeout")]
    pub default_timeout: Duration,
    /// Maximum retries on invalid input
    #[serde(default = "default_ivr_retries")]
    pub max_retries: u32,
    /// Invalid input prompt
    #[serde(default = "default_invalid_prompt")]
    pub invalid_input_prompt: String,
    /// Timeout prompt
    #[serde(default = "default_timeout_prompt")]
    pub timeout_prompt: String,
    /// Enable barge-in (interrupt prompts with DTMF)
    #[serde(default = "default_barge_in")]
    pub barge_in: bool,
}

fn default_ivr_timeout() -> Duration {
    Duration::from_secs(10)
}

fn default_ivr_retries() -> u32 {
    3
}

fn default_invalid_prompt() -> String {
    "Invalid selection. Please try again.".to_string()
}

fn default_timeout_prompt() -> String {
    "We didn't receive your input. Please try again.".to_string()
}

fn default_barge_in() -> bool {
    true
}

impl Default for IvrConfig {
    fn default() -> Self {
        Self {
            default_timeout: default_ivr_timeout(),
            max_retries: default_ivr_retries(),
            invalid_input_prompt: default_invalid_prompt(),
            timeout_prompt: default_timeout_prompt(),
            barge_in: default_barge_in(),
        }
    }
}

// Humantime serde module for Duration serialization
mod humantime_serde {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::time::Duration;

    pub fn serialize<S>(duration: &Duration, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let s = humantime::format_duration(*duration).to_string();
        s.serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Duration, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        humantime::parse_duration(&s).map_err(serde::de::Error::custom)
    }
}
