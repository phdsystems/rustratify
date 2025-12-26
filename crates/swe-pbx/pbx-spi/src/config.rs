//! Configuration types for PBX providers.
//!
//! Defines configuration structures for different PBX backends:
//! - Asterisk (AMI/ARI)
//! - Twilio
//! - Custom SIP
//!
//! Note: Sensitive fields (passwords, tokens, secrets) are redacted in Debug output.

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::fmt;
use std::path::Path;
use std::time::Duration;
use typed_builder::TypedBuilder;

/// Load configuration from a JSON file.
fn load_json<T: DeserializeOwned>(path: &Path) -> Result<T, ConfigError> {
    let content =
        std::fs::read_to_string(path).map_err(|e| ConfigError::Io(e.to_string()))?;
    serde_json::from_str(&content).map_err(|e| ConfigError::JsonParse(e.to_string()))
}

/// Helper to format a redacted secret field.
fn redact(_secret: &str) -> &'static str {
    "***REDACTED***"
}

/// Configuration validation error.
#[derive(Debug, Clone, thiserror::Error)]
pub enum ConfigError {
    /// Required field is missing or empty.
    #[error("Missing required field: {0}")]
    MissingField(&'static str),

    /// Field has invalid format.
    #[error("Invalid {field}: {message}")]
    InvalidFormat {
        field: &'static str,
        message: String,
    },

    /// Invalid URL format.
    #[error("Invalid URL for {0}: {1}")]
    InvalidUrl(&'static str, String),

    /// IO error reading config file.
    #[error("IO error: {0}")]
    Io(String),

    /// JSON parsing error.
    #[error("JSON parse error: {0}")]
    JsonParse(String),

    /// TOML parsing error.
    #[error("TOML parse error: {0}")]
    TomlParse(String),
}

/// Trait for validatable configuration.
pub trait Validatable {
    /// Validate the configuration.
    fn validate(&self) -> Result<(), ConfigError>;
}

/// Common provider configuration.
#[derive(Debug, Clone, Serialize, Deserialize, TypedBuilder)]
pub struct ProviderConfig {
    /// Provider name/identifier
    #[builder(setter(into))]
    pub name: String,
    /// Whether this provider is enabled
    #[builder(default = true)]
    pub enabled: bool,
    /// Connection timeout
    #[serde(with = "humantime_serde", default = "default_timeout")]
    #[builder(default = default_timeout())]
    pub timeout: Duration,
    /// Maximum retry attempts
    #[serde(default = "default_retries")]
    #[builder(default = default_retries())]
    pub max_retries: u32,
    /// Retry delay
    #[serde(with = "humantime_serde", default = "default_retry_delay")]
    #[builder(default = default_retry_delay())]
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
#[derive(Clone, Serialize, Deserialize, TypedBuilder)]
pub struct AsteriskAmiConfig {
    /// AMI host address
    #[builder(setter(into), default = "localhost".to_string())]
    pub host: String,
    /// AMI port (default: 5038)
    #[serde(default = "default_ami_port")]
    #[builder(default = default_ami_port())]
    pub port: u16,
    /// AMI username
    #[builder(setter(into))]
    pub username: String,
    /// AMI secret/password (redacted in Debug)
    #[builder(setter(into))]
    pub secret: String,
    /// Enable TLS
    #[serde(default)]
    #[builder(default = false)]
    pub tls: bool,
}

impl fmt::Debug for AsteriskAmiConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AsteriskAmiConfig")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("username", &self.username)
            .field("secret", &redact(&self.secret))
            .field("tls", &self.tls)
            .finish()
    }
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

impl Validatable for AsteriskAmiConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        if self.host.is_empty() {
            return Err(ConfigError::MissingField("host"));
        }
        if self.username.is_empty() {
            return Err(ConfigError::MissingField("username"));
        }
        if self.secret.is_empty() {
            return Err(ConfigError::MissingField("secret"));
        }
        Ok(())
    }
}

impl AsteriskAmiConfig {
    /// Create config from environment variables.
    ///
    /// Expected variables:
    /// - ASTERISK_AMI_HOST (optional, defaults to "localhost")
    /// - ASTERISK_AMI_PORT (optional, defaults to 5038)
    /// - ASTERISK_AMI_USER (required)
    /// - ASTERISK_AMI_SECRET (required)
    /// - ASTERISK_AMI_TLS (optional, "true" or "1" to enable)
    pub fn from_env() -> Result<Self, std::env::VarError> {
        Ok(Self {
            host: std::env::var("ASTERISK_AMI_HOST").unwrap_or_else(|_| "localhost".to_string()),
            port: std::env::var("ASTERISK_AMI_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or_else(default_ami_port),
            username: std::env::var("ASTERISK_AMI_USER")?,
            secret: std::env::var("ASTERISK_AMI_SECRET")?,
            tls: std::env::var("ASTERISK_AMI_TLS")
                .map(|v| v == "true" || v == "1")
                .unwrap_or(false),
        })
    }
}

/// Asterisk REST Interface (ARI) configuration.
#[derive(Clone, Serialize, Deserialize, TypedBuilder)]
pub struct AsteriskAriConfig {
    /// ARI base URL (e.g., http://localhost:8088/ari)
    #[builder(setter(into), default = "http://localhost:8088/ari".to_string())]
    pub base_url: String,
    /// ARI username
    #[builder(setter(into))]
    pub username: String,
    /// ARI password (redacted in Debug)
    #[builder(setter(into))]
    pub password: String,
    /// Application name for ARI events
    #[builder(setter(into), default = "swe-pbx".to_string())]
    pub app_name: String,
}

impl fmt::Debug for AsteriskAriConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AsteriskAriConfig")
            .field("base_url", &self.base_url)
            .field("username", &self.username)
            .field("password", &redact(&self.password))
            .field("app_name", &self.app_name)
            .finish()
    }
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

impl Validatable for AsteriskAriConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        if self.base_url.is_empty() {
            return Err(ConfigError::MissingField("base_url"));
        }
        if !self.base_url.starts_with("http://") && !self.base_url.starts_with("https://") {
            return Err(ConfigError::InvalidUrl(
                "base_url",
                "must be http:// or https://".to_string(),
            ));
        }
        if self.username.is_empty() {
            return Err(ConfigError::MissingField("username"));
        }
        if self.password.is_empty() {
            return Err(ConfigError::MissingField("password"));
        }
        if self.app_name.is_empty() {
            return Err(ConfigError::MissingField("app_name"));
        }
        Ok(())
    }
}

/// Combined Asterisk configuration.
#[derive(Debug, Clone, Serialize, Deserialize, TypedBuilder)]
pub struct AsteriskConfig {
    /// Common provider config
    #[serde(flatten)]
    #[builder(default)]
    pub provider: ProviderConfig,
    /// AMI configuration (for call control)
    #[builder(default, setter(strip_option))]
    pub ami: Option<AsteriskAmiConfig>,
    /// ARI configuration (for advanced features)
    #[builder(default, setter(strip_option))]
    pub ari: Option<AsteriskAriConfig>,
    /// Default context for originating calls
    #[serde(default = "default_context")]
    #[builder(setter(into), default = "default".to_string())]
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

impl AsteriskConfig {
    /// Load config from a JSON file.
    ///
    /// # Example
    /// ```json
    /// {
    ///   "name": "asterisk-prod",
    ///   "ami": {
    ///     "host": "pbx.example.com",
    ///     "username": "admin",
    ///     "secret": "secret123"
    ///   },
    ///   "default_context": "from-internal"
    /// }
    /// ```
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        load_json(path.as_ref())
    }
}

/// Twilio API configuration.
#[derive(Clone, Serialize, Deserialize, TypedBuilder)]
pub struct TwilioConfig {
    /// Common provider config
    #[serde(flatten)]
    #[builder(default)]
    pub provider: ProviderConfig,
    /// Twilio Account SID
    #[builder(setter(into))]
    pub account_sid: String,
    /// Twilio Auth Token (redacted in Debug)
    #[builder(setter(into))]
    pub auth_token: String,
    /// Default from phone number (E.164 format)
    #[builder(setter(into))]
    pub default_from: String,
    /// Webhook base URL for TwiML callbacks
    #[builder(default, setter(strip_option, into))]
    pub webhook_base_url: Option<String>,
    /// API base URL (for testing/proxy)
    #[serde(default = "default_twilio_api_url")]
    #[builder(setter(into), default = default_twilio_api_url())]
    pub api_base_url: String,
}

impl fmt::Debug for TwilioConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TwilioConfig")
            .field("provider", &self.provider)
            .field("account_sid", &self.account_sid)
            .field("auth_token", &redact(&self.auth_token))
            .field("default_from", &self.default_from)
            .field("webhook_base_url", &self.webhook_base_url)
            .field("api_base_url", &self.api_base_url)
            .finish()
    }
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

    /// Load config from a JSON file.
    ///
    /// # Example
    /// ```json
    /// {
    ///   "account_sid": "ACxxxxxx",
    ///   "auth_token": "your_token",
    ///   "default_from": "+15551234567",
    ///   "webhook_base_url": "https://example.com/webhooks"
    /// }
    /// ```
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        load_json(path.as_ref())
    }
}

impl Validatable for TwilioConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        if self.account_sid.is_empty() {
            return Err(ConfigError::MissingField("account_sid"));
        }
        if !self.account_sid.starts_with("AC") {
            return Err(ConfigError::InvalidFormat {
                field: "account_sid",
                message: "must start with 'AC'".to_string(),
            });
        }
        if self.auth_token.is_empty() {
            return Err(ConfigError::MissingField("auth_token"));
        }
        if self.default_from.is_empty() {
            return Err(ConfigError::MissingField("default_from"));
        }
        if !self.default_from.starts_with('+') {
            return Err(ConfigError::InvalidFormat {
                field: "default_from",
                message: "must be E.164 format (start with '+')".to_string(),
            });
        }
        if let Some(ref url) = self.webhook_base_url {
            if !url.starts_with("http://") && !url.starts_with("https://") {
                return Err(ConfigError::InvalidUrl(
                    "webhook_base_url",
                    "must be http:// or https://".to_string(),
                ));
            }
        }
        Ok(())
    }
}

/// Custom SIP provider configuration.
#[derive(Clone, Serialize, Deserialize, TypedBuilder)]
pub struct CustomSipConfig {
    /// Common provider config
    #[serde(flatten)]
    #[builder(default)]
    pub provider: ProviderConfig,
    /// SIP server host
    #[builder(setter(into))]
    pub sip_host: String,
    /// SIP port
    #[serde(default = "default_sip_port")]
    #[builder(default = default_sip_port())]
    pub sip_port: u16,
    /// SIP transport (UDP/TCP/TLS)
    #[serde(default)]
    #[builder(default)]
    pub transport: SipTransport,
    /// SIP username
    #[builder(default, setter(strip_option, into))]
    pub username: Option<String>,
    /// SIP password (redacted in Debug)
    #[builder(default, setter(strip_option, into))]
    pub password: Option<String>,
    /// SIP realm for authentication
    #[builder(default, setter(strip_option, into))]
    pub realm: Option<String>,
    /// Enable SRTP for media encryption
    #[serde(default)]
    #[builder(default = false)]
    pub srtp: bool,
}

impl fmt::Debug for CustomSipConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CustomSipConfig")
            .field("provider", &self.provider)
            .field("sip_host", &self.sip_host)
            .field("sip_port", &self.sip_port)
            .field("transport", &self.transport)
            .field("username", &self.username)
            .field("password", &self.password.as_ref().map(|p| redact(p)))
            .field("realm", &self.realm)
            .field("srtp", &self.srtp)
            .finish()
    }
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

impl Validatable for CustomSipConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        if self.sip_host.is_empty() {
            return Err(ConfigError::MissingField("sip_host"));
        }
        Ok(())
    }
}

impl CustomSipConfig {
    /// Create config from environment variables.
    ///
    /// Expected variables:
    /// - SIP_HOST (required)
    /// - SIP_PORT (optional, defaults to 5060)
    /// - SIP_TRANSPORT (optional: udp, tcp, tls, ws, wss)
    /// - SIP_USERNAME (optional)
    /// - SIP_PASSWORD (optional)
    /// - SIP_REALM (optional)
    /// - SIP_SRTP (optional, "true" or "1" to enable)
    pub fn from_env() -> Result<Self, std::env::VarError> {
        let transport = std::env::var("SIP_TRANSPORT")
            .ok()
            .and_then(|t| match t.to_lowercase().as_str() {
                "udp" => Some(SipTransport::Udp),
                "tcp" => Some(SipTransport::Tcp),
                "tls" => Some(SipTransport::Tls),
                "ws" => Some(SipTransport::Ws),
                "wss" => Some(SipTransport::Wss),
                _ => None,
            })
            .unwrap_or_default();

        Ok(Self {
            provider: ProviderConfig {
                name: "custom-sip".to_string(),
                ..Default::default()
            },
            sip_host: std::env::var("SIP_HOST")?,
            sip_port: std::env::var("SIP_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or_else(default_sip_port),
            transport,
            username: std::env::var("SIP_USERNAME").ok(),
            password: std::env::var("SIP_PASSWORD").ok(),
            realm: std::env::var("SIP_REALM").ok(),
            srtp: std::env::var("SIP_SRTP")
                .map(|v| v == "true" || v == "1")
                .unwrap_or(false),
        })
    }

    /// Load config from a JSON file.
    ///
    /// # Example
    /// ```json
    /// {
    ///   "sip_host": "sip.example.com",
    ///   "sip_port": 5061,
    ///   "transport": "tls",
    ///   "username": "user",
    ///   "password": "pass"
    /// }
    /// ```
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        load_json(path.as_ref())
    }
}

/// IVR configuration.
#[derive(Debug, Clone, Serialize, Deserialize, TypedBuilder)]
pub struct IvrConfig {
    /// Default timeout for menu selections
    #[serde(with = "humantime_serde", default = "default_ivr_timeout")]
    #[builder(default = default_ivr_timeout())]
    pub default_timeout: Duration,
    /// Maximum retries on invalid input
    #[serde(default = "default_ivr_retries")]
    #[builder(default = default_ivr_retries())]
    pub max_retries: u32,
    /// Invalid input prompt
    #[serde(default = "default_invalid_prompt")]
    #[builder(setter(into), default = default_invalid_prompt())]
    pub invalid_input_prompt: String,
    /// Timeout prompt
    #[serde(default = "default_timeout_prompt")]
    #[builder(setter(into), default = default_timeout_prompt())]
    pub timeout_prompt: String,
    /// Enable barge-in (interrupt prompts with DTMF)
    #[serde(default = "default_barge_in")]
    #[builder(default = default_barge_in())]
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

impl IvrConfig {
    /// Load config from a JSON file.
    ///
    /// # Example
    /// ```json
    /// {
    ///   "default_timeout": "15s",
    ///   "max_retries": 5,
    ///   "invalid_input_prompt": "Sorry, that's not valid.",
    ///   "barge_in": false
    /// }
    /// ```
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        load_json(path.as_ref())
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
