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

    /// Insecure configuration (TLS required but not enabled).
    #[error("Insecure configuration: {0}")]
    InsecureConfig(String),
}

/// Security warning for configuration issues that don't prevent operation
/// but should be addressed in production.
#[derive(Debug, Clone)]
pub struct SecurityWarning {
    /// Warning code for programmatic handling
    pub code: &'static str,
    /// Human-readable warning message
    pub message: String,
    /// Suggested remediation
    pub remediation: String,
}

impl fmt::Display for SecurityWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}: {}", self.code, self.message, self.remediation)
    }
}

/// Trait for validatable configuration.
pub trait Validatable {
    /// Validate the configuration.
    fn validate(&self) -> Result<(), ConfigError>;

    /// Check for security warnings (non-fatal but should be addressed).
    /// Default implementation returns no warnings.
    fn security_warnings(&self) -> Vec<SecurityWarning> {
        Vec::new()
    }

    /// Validate and return any security warnings.
    /// Returns Err if validation fails, Ok with warnings otherwise.
    fn validate_with_warnings(&self) -> Result<Vec<SecurityWarning>, ConfigError> {
        self.validate()?;
        Ok(self.security_warnings())
    }
}

/// Check if a host is localhost (safe for non-TLS).
fn is_localhost(host: &str) -> bool {
    let host_lower = host.to_lowercase();
    host_lower == "localhost"
        || host_lower == "127.0.0.1"
        || host_lower == "::1"
        || host_lower.starts_with("127.")
}

/// Extract host from a URL string.
fn extract_host_from_url(url: &str) -> Option<&str> {
    // Simple extraction: skip protocol, get host part
    let without_protocol = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .or_else(|| url.strip_prefix("wss://"))
        .or_else(|| url.strip_prefix("ws://"))?;

    // Get host (before port or path)
    without_protocol
        .split('/')
        .next()
        .and_then(|host_port| host_port.split(':').next())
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

    fn security_warnings(&self) -> Vec<SecurityWarning> {
        let mut warnings = Vec::new();

        // Warn if connecting to remote host without TLS
        if !is_localhost(&self.host) && !self.tls {
            warnings.push(SecurityWarning {
                code: "AMI_NO_TLS",
                message: format!(
                    "Asterisk AMI connection to '{}' is not using TLS",
                    self.host
                ),
                remediation: "Enable TLS with .tls(true) for remote connections".to_string(),
            });
        }

        warnings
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
    /// ARI base URL (e.g., http://localhost:8088/ari or https://pbx.example.com:8089/ari)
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
    /// WebSocket URL for ARI events (e.g., ws://localhost:8088/ari/events or wss://...)
    /// If not set, derived from base_url
    #[builder(default, setter(strip_option, into))]
    #[serde(default)]
    pub ws_url: Option<String>,
    /// Skip TLS certificate verification (DANGEROUS - only for development)
    #[builder(default = false)]
    #[serde(default)]
    pub insecure_skip_verify: bool,
}

impl fmt::Debug for AsteriskAriConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AsteriskAriConfig")
            .field("base_url", &self.base_url)
            .field("username", &self.username)
            .field("password", &redact(&self.password))
            .field("app_name", &self.app_name)
            .field("ws_url", &self.ws_url)
            .field("insecure_skip_verify", &self.insecure_skip_verify)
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
            ws_url: None,
            insecure_skip_verify: false,
        }
    }
}

impl AsteriskAriConfig {
    /// Check if the configuration uses TLS (HTTPS/WSS).
    pub fn uses_tls(&self) -> bool {
        self.base_url.starts_with("https://")
    }

    /// Get the WebSocket URL for ARI events.
    /// If ws_url is set, returns it; otherwise derives from base_url.
    pub fn websocket_url(&self) -> String {
        if let Some(ref ws) = self.ws_url {
            ws.clone()
        } else {
            // Derive from base_url: http -> ws, https -> wss
            let ws_url = self
                .base_url
                .replace("https://", "wss://")
                .replace("http://", "ws://");
            format!("{}/events?app={}", ws_url, self.app_name)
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

    fn security_warnings(&self) -> Vec<SecurityWarning> {
        let mut warnings = Vec::new();

        // Check if remote host without TLS
        if let Some(host) = extract_host_from_url(&self.base_url) {
            if !is_localhost(host) && !self.uses_tls() {
                warnings.push(SecurityWarning {
                    code: "ARI_NO_TLS",
                    message: format!(
                        "Asterisk ARI connection to '{}' is not using HTTPS",
                        host
                    ),
                    remediation: "Use https:// URL for remote connections".to_string(),
                });
            }
        }

        // Warn if certificate verification is disabled
        if self.insecure_skip_verify {
            warnings.push(SecurityWarning {
                code: "ARI_INSECURE_TLS",
                message: "TLS certificate verification is disabled".to_string(),
                remediation: "Enable certificate verification in production".to_string(),
            });
        }

        warnings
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

    fn security_warnings(&self) -> Vec<SecurityWarning> {
        let mut warnings = Vec::new();

        // Twilio API should always use HTTPS
        if !self.api_base_url.starts_with("https://") {
            warnings.push(SecurityWarning {
                code: "TWILIO_NO_TLS",
                message: "Twilio API URL is not using HTTPS".to_string(),
                remediation: "Use https://api.twilio.com (default)".to_string(),
            });
        }

        // Webhook should use HTTPS in production
        if let Some(ref url) = self.webhook_base_url {
            if !url.starts_with("https://") {
                warnings.push(SecurityWarning {
                    code: "TWILIO_WEBHOOK_NO_TLS",
                    message: "Webhook URL is not using HTTPS".to_string(),
                    remediation: "Use HTTPS for webhook URLs in production".to_string(),
                });
            }
        }

        warnings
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
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SipTransport {
    #[default]
    Udp,
    Tcp,
    Tls,
    Ws,
    Wss,
}

impl SipTransport {
    /// Check if this transport uses TLS encryption.
    pub fn is_secure(&self) -> bool {
        matches!(self, SipTransport::Tls | SipTransport::Wss)
    }

    /// Get the default port for this transport.
    pub fn default_port(&self) -> u16 {
        match self {
            SipTransport::Udp | SipTransport::Tcp => 5060,
            SipTransport::Tls => 5061,
            SipTransport::Ws => 8080,
            SipTransport::Wss => 8443,
        }
    }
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

    fn security_warnings(&self) -> Vec<SecurityWarning> {
        let mut warnings = Vec::new();

        let has_credentials = self.username.is_some() || self.password.is_some();
        let is_remote = !is_localhost(&self.sip_host);

        // Warn if using credentials over insecure transport
        if has_credentials && !self.transport.is_secure() {
            warnings.push(SecurityWarning {
                code: "SIP_CREDENTIALS_NO_TLS",
                message: format!(
                    "SIP credentials transmitted over insecure transport ({:?})",
                    self.transport
                ),
                remediation: "Use SipTransport::Tls or SipTransport::Wss".to_string(),
            });
        }

        // Warn if remote host without TLS
        if is_remote && !self.transport.is_secure() {
            warnings.push(SecurityWarning {
                code: "SIP_REMOTE_NO_TLS",
                message: format!(
                    "SIP connection to '{}' is not using TLS",
                    self.sip_host
                ),
                remediation: "Use SipTransport::Tls for remote connections".to_string(),
            });
        }

        // Warn if SRTP is enabled but transport is not secure (media key exchange vulnerable)
        if self.srtp && !self.transport.is_secure() {
            warnings.push(SecurityWarning {
                code: "SIP_SRTP_NO_TLS",
                message: "SRTP enabled but signaling transport is not secure".to_string(),
                remediation: "Use TLS transport when SRTP is enabled for full security".to_string(),
            });
        }

        warnings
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

#[cfg(test)]
mod tests {
    use super::*;

    // Helper function tests
    #[test]
    fn test_is_localhost() {
        assert!(is_localhost("localhost"));
        assert!(is_localhost("LOCALHOST"));
        assert!(is_localhost("127.0.0.1"));
        assert!(is_localhost("127.0.0.2"));
        assert!(is_localhost("::1"));
        assert!(!is_localhost("192.168.1.1"));
        assert!(!is_localhost("pbx.example.com"));
    }

    #[test]
    fn test_extract_host_from_url() {
        assert_eq!(extract_host_from_url("http://localhost:8088"), Some("localhost"));
        assert_eq!(extract_host_from_url("https://pbx.example.com/api"), Some("pbx.example.com"));
        assert_eq!(extract_host_from_url("http://192.168.1.1:8080/path"), Some("192.168.1.1"));
        assert_eq!(extract_host_from_url("invalid-url"), None);
    }

    // SipTransport tests
    #[test]
    fn test_sip_transport_is_secure() {
        assert!(!SipTransport::Udp.is_secure());
        assert!(!SipTransport::Tcp.is_secure());
        assert!(SipTransport::Tls.is_secure());
        assert!(!SipTransport::Ws.is_secure());
        assert!(SipTransport::Wss.is_secure());
    }

    #[test]
    fn test_sip_transport_default_port() {
        assert_eq!(SipTransport::Udp.default_port(), 5060);
        assert_eq!(SipTransport::Tcp.default_port(), 5060);
        assert_eq!(SipTransport::Tls.default_port(), 5061);
        assert_eq!(SipTransport::Ws.default_port(), 8080);
        assert_eq!(SipTransport::Wss.default_port(), 8443);
    }

    // AsteriskAmiConfig security warnings
    #[test]
    fn test_ami_localhost_no_warnings() {
        let config = AsteriskAmiConfig {
            host: "localhost".to_string(),
            tls: false,
            ..Default::default()
        };
        assert!(config.security_warnings().is_empty());
    }

    #[test]
    fn test_ami_remote_no_tls_warning() {
        let config = AsteriskAmiConfig {
            host: "pbx.example.com".to_string(),
            tls: false,
            ..Default::default()
        };
        let warnings = config.security_warnings();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].code, "AMI_NO_TLS");
    }

    #[test]
    fn test_ami_remote_with_tls_no_warnings() {
        let config = AsteriskAmiConfig {
            host: "pbx.example.com".to_string(),
            tls: true,
            ..Default::default()
        };
        assert!(config.security_warnings().is_empty());
    }

    // AsteriskAriConfig security warnings
    #[test]
    fn test_ari_localhost_http_no_warnings() {
        let config = AsteriskAriConfig {
            base_url: "http://localhost:8088".to_string(),
            ..Default::default()
        };
        assert!(config.security_warnings().is_empty());
    }

    #[test]
    fn test_ari_remote_http_warning() {
        let config = AsteriskAriConfig {
            base_url: "http://pbx.example.com:8088".to_string(),
            username: "user".to_string(),
            password: "pass".to_string(),
            app_name: "app".to_string(),
            ..Default::default()
        };
        let warnings = config.security_warnings();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].code, "ARI_NO_TLS");
    }

    #[test]
    fn test_ari_https_no_warning() {
        let config = AsteriskAriConfig {
            base_url: "https://pbx.example.com:8089".to_string(),
            username: "user".to_string(),
            password: "pass".to_string(),
            app_name: "app".to_string(),
            ..Default::default()
        };
        assert!(config.security_warnings().is_empty());
    }

    #[test]
    fn test_ari_insecure_skip_verify_warning() {
        let config = AsteriskAriConfig {
            base_url: "https://localhost:8089".to_string(),
            insecure_skip_verify: true,
            ..Default::default()
        };
        let warnings = config.security_warnings();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].code, "ARI_INSECURE_TLS");
    }

    #[test]
    fn test_ari_uses_tls() {
        let http_config = AsteriskAriConfig {
            base_url: "http://localhost:8088".to_string(),
            ..Default::default()
        };
        assert!(!http_config.uses_tls());

        let https_config = AsteriskAriConfig {
            base_url: "https://localhost:8089".to_string(),
            ..Default::default()
        };
        assert!(https_config.uses_tls());
    }

    // TwilioConfig security warnings
    #[test]
    fn test_twilio_https_no_warnings() {
        let config = TwilioConfig {
            api_base_url: "https://api.twilio.com".to_string(),
            webhook_base_url: Some("https://example.com/webhook".to_string()),
            ..Default::default()
        };
        assert!(config.security_warnings().is_empty());
    }

    #[test]
    fn test_twilio_http_api_warning() {
        let config = TwilioConfig {
            api_base_url: "http://api.twilio.com".to_string(),
            ..Default::default()
        };
        let warnings = config.security_warnings();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].code, "TWILIO_NO_TLS");
    }

    #[test]
    fn test_twilio_http_webhook_warning() {
        let config = TwilioConfig {
            api_base_url: "https://api.twilio.com".to_string(),
            webhook_base_url: Some("http://example.com/webhook".to_string()),
            ..Default::default()
        };
        let warnings = config.security_warnings();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].code, "TWILIO_WEBHOOK_NO_TLS");
    }

    // CustomSipConfig security warnings
    #[test]
    fn test_sip_localhost_udp_no_warnings() {
        let config = CustomSipConfig {
            sip_host: "localhost".to_string(),
            transport: SipTransport::Udp,
            ..Default::default()
        };
        assert!(config.security_warnings().is_empty());
    }

    #[test]
    fn test_sip_remote_no_tls_warning() {
        let config = CustomSipConfig {
            sip_host: "sip.example.com".to_string(),
            transport: SipTransport::Tcp,
            ..Default::default()
        };
        let warnings = config.security_warnings();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].code, "SIP_REMOTE_NO_TLS");
    }

    #[test]
    fn test_sip_credentials_no_tls_warning() {
        let config = CustomSipConfig {
            sip_host: "localhost".to_string(),
            transport: SipTransport::Tcp,
            username: Some("user".to_string()),
            password: Some("pass".to_string()),
            ..Default::default()
        };
        let warnings = config.security_warnings();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].code, "SIP_CREDENTIALS_NO_TLS");
    }

    #[test]
    fn test_sip_srtp_no_tls_warning() {
        let config = CustomSipConfig {
            sip_host: "localhost".to_string(),
            transport: SipTransport::Udp,
            srtp: true,
            ..Default::default()
        };
        let warnings = config.security_warnings();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].code, "SIP_SRTP_NO_TLS");
    }

    #[test]
    fn test_sip_remote_with_credentials_multiple_warnings() {
        let config = CustomSipConfig {
            sip_host: "sip.example.com".to_string(),
            transport: SipTransport::Tcp,
            username: Some("user".to_string()),
            password: Some("pass".to_string()),
            ..Default::default()
        };
        let warnings = config.security_warnings();
        assert_eq!(warnings.len(), 2);
        let codes: Vec<_> = warnings.iter().map(|w| w.code).collect();
        assert!(codes.contains(&"SIP_CREDENTIALS_NO_TLS"));
        assert!(codes.contains(&"SIP_REMOTE_NO_TLS"));
    }

    #[test]
    fn test_sip_tls_transport_no_warnings() {
        let config = CustomSipConfig {
            sip_host: "sip.example.com".to_string(),
            transport: SipTransport::Tls,
            username: Some("user".to_string()),
            password: Some("pass".to_string()),
            srtp: true,
            ..Default::default()
        };
        assert!(config.security_warnings().is_empty());
    }

    // Validatable trait tests
    #[test]
    fn test_validate_with_warnings_success() {
        let config = AsteriskAmiConfig {
            host: "pbx.example.com".to_string(),
            tls: false,
            username: "admin".to_string(),
            secret: "secret".to_string(),
            ..Default::default()
        };
        let result = config.validate_with_warnings();
        assert!(result.is_ok());
        let warnings = result.unwrap();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].code, "AMI_NO_TLS");
    }

    #[test]
    fn test_validate_with_warnings_failure() {
        let config = AsteriskAmiConfig {
            host: "".to_string(), // Invalid
            ..Default::default()
        };
        let result = config.validate_with_warnings();
        assert!(result.is_err());
    }

    // SecurityWarning struct tests
    #[test]
    fn test_security_warning_debug() {
        let warning = SecurityWarning {
            code: "TEST_CODE",
            message: "Test message".to_string(),
            remediation: "Fix it".to_string(),
        };
        let debug = format!("{:?}", warning);
        assert!(debug.contains("TEST_CODE"));
        assert!(debug.contains("Test message"));
    }

    #[test]
    fn test_security_warning_clone() {
        let warning = SecurityWarning {
            code: "TEST_CODE",
            message: "Test message".to_string(),
            remediation: "Fix it".to_string(),
        };
        let cloned = warning.clone();
        assert_eq!(warning.code, cloned.code);
        assert_eq!(warning.message, cloned.message);
        assert_eq!(warning.remediation, cloned.remediation);
    }
}
